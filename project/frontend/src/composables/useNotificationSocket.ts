/**
 * useNotificationSocket —— 个人通知的 WebSocket 实时通道（模块级单连接）
 *
 * 约定（后端契约见 `docs/contract/02-事件契约.md` §8）：
 * - 建连前先 `POST /ws/ticket` 换一次性票据，URL 只带 `?ticket=`，**不把 Bearer 令牌放进 URL**；
 * - 服务端帧：`{type,event_id,seq,ts,payload}`，`hello` 帧自带权威未读数；
 * - 事件只是「有事发生」的提示，收到后重拉 `/notifications` 取权威列表，
 *   丢事件不影响最终一致性（WS 只做加速，REST 才是事实来源）；
 * - `event_id` 去重（LRU 500），断线指数退避重连（1s → 30s 封顶），25s 心跳。
 *
 * 单连接的由来：顶栏铃铛与咨询页都要收事件。若每个组件各建一条连接，
 * 一个页面会出现多条 WS、事件重复处理。因此 socket 与状态提到模块级，
 * 用引用计数决定何时真正建连/断开，业务页面通过 `subscribeRealtime` 订阅事件。
 */
import { onBeforeUnmount, onMounted, ref } from "vue";
import { ElNotification } from "element-plus";
import { getToken } from "@/utils/storage.ts";
import {
  createWsTicketApi,
  getNotificationListApi,
  getUnreadCountApi,
  markNotificationReadApi,
  type NotificationItem
} from "@/api/notification.ts";

const RECONNECT_BASE_MS = 1000;
const RECONNECT_MAX_MS = 30_000;
const HEARTBEAT_MS = 25_000;
/** event_id 去重窗口：服务端重连补发/网络重复投递都靠它兜底。 */
const DEDUPE_LIMIT = 500;

/** 需要弹提示的业务事件（`chat.message` 单独处理：命中当前会话时不打扰）。 */
const TOAST_EVENTS = new Set(["notification.created", "job.published", "resume.reviewed"]);

interface WsEnvelope {
  type?: string;
  event_id?: string;
  seq?: number;
  ts?: string;
  payload?: Record<string, unknown>;
}

type RealtimeListener = (envelope: WsEnvelope) => void;

// ---- 模块级共享状态：所有调用方看到同一份未读与列表 ----
const items = ref<NotificationItem[]>([]);
const unread = ref(0);
const connected = ref(false);
const loading = ref(false);

/** 当前正在查看的咨询会话：命中时 `chat.message` 不再弹提示（页面内联追加即可）。 */
const activeChatSession = ref<string | null>(null);

let socket: WebSocket | null = null;
let retryTimer: ReturnType<typeof setTimeout> | undefined;
let heartbeat: ReturnType<typeof setInterval> | undefined;
let retries = 0;
/** 引用计数：0 时才真正断开，避免一个组件卸载把别人的连接关掉。 */
let consumers = 0;
/** 业务页面的订阅者（咨询页据此追加消息）。 */
const listeners = new Set<RealtimeListener>();
/** event_id 去重：Set 保序，超限时丢最旧的一条。 */
const seenEvents = new Set<string>();

/** 声明「我正在看哪个咨询会话」，传 `null` 表示离开。 */
export const setActiveChatSession = (id: string | null): void => {
  activeChatSession.value = id;
};

/** 订阅实时事件（返回取消函数）。回调抛错不影响其他订阅者。 */
export const subscribeRealtime = (handler: RealtimeListener): (() => void) => {
  listeners.add(handler);
  return () => listeners.delete(handler);
};

const remember = (eventId: string | undefined): boolean => {
  if (!eventId) return true;
  if (seenEvents.has(eventId)) return false;
  seenEvents.add(eventId);
  if (seenEvents.size > DEDUPE_LIMIT) {
    const oldest = seenEvents.values().next().value;
    if (oldest) seenEvents.delete(oldest);
  }
  return true;
};

/** 拼 WebSocket 地址：同源走相对路径，绝对 API 前缀则替换协议 */
const buildWsUrl = (ticket: string): string => {
  const base = (import.meta.env.VITE_WEB_BASE_API as string | undefined) || "/api/v1";
  const prefix = base.startsWith("http")
    ? base.replace(/^http/, "ws")
    : `${window.location.protocol === "https:" ? "wss" : "ws"}://${window.location.host}${base}`;
  return `${prefix.replace(/\/$/, "")}/ws/notifications?ticket=${encodeURIComponent(ticket)}`;
};

const refresh = async () => {
  loading.value = true;
  try {
    const res = await getNotificationListApi({ page: 1, page_size: 10 });
    items.value = res.list;
    unread.value = res.unread_count;
  } catch {
    // 未登录/网络异常时静默：铃铛不是主流程，不弹错误打断用户
  } finally {
    loading.value = false;
  }
};

/** 只对账未读数（重连成功后调用，比拉整页便宜）。 */
const syncUnread = async () => {
  try {
    const res = await getUnreadCountApi();
    unread.value = res.count;
  } catch {
    // 静默，等下一次事件或手动刷新
  }
};

const stop = () => {
  if (retryTimer) clearTimeout(retryTimer);
  if (heartbeat) clearInterval(heartbeat);
  retryTimer = undefined;
  heartbeat = undefined;
  socket?.close();
  socket = null;
  connected.value = false;
};

const notifySubscribers = (envelope: WsEnvelope) => {
  listeners.forEach((handler) => {
    try {
      handler(envelope);
    } catch (error) {
      console.warn("[realtime] 订阅者处理事件失败", error);
    }
  });
};

const handleEnvelope = (envelope: WsEnvelope) => {
  const type = envelope.type ?? "";
  if (type === "pong") return;
  if (!remember(envelope.event_id)) return;

  if (type === "hello") {
    const count = envelope.payload?.unread;
    if (typeof count === "number") unread.value = count;
    return;
  }

  if (type === "unread.changed") {
    const count = envelope.payload?.count;
    if (typeof count === "number") unread.value = count;
    return;
  }

  if (type === "lagged") {
    // 服务端丢弃了积压事件：全量对账一次
    refresh();
    return;
  }

  if (type === "chat.message") {
    const sessionId =
      typeof envelope.payload?.session_id === "string" ? envelope.payload.session_id : "";
    // 正在看这个会话：页面自己追加消息，不弹全局提示
    if (sessionId && sessionId === activeChatSession.value) return;
    // `notified=false` 表示对方已有未读、本次没有写站内通知，铃铛无需变化
    if (envelope.payload?.notified === false) return;
    refresh();
    const title = typeof envelope.payload?.title === "string" ? envelope.payload.title : "";
    const content = typeof envelope.payload?.content === "string" ? envelope.payload.content : "";
    if (title) {
      ElNotification({
        title,
        message: content,
        type: "info",
        duration: 4500,
        position: "bottom-right"
      });
    }
    return;
  }

  if (TOAST_EVENTS.has(type)) {
    // 先刷新权威列表，再按 payload 里的标题做轻提示（payload 只用于展示）
    refresh();
    const title = typeof envelope.payload?.title === "string" ? envelope.payload.title : "";
    const content = typeof envelope.payload?.content === "string" ? envelope.payload.content : "";
    if (title) {
      ElNotification({
        title,
        message: content,
        type: type === "resume.reviewed" ? "success" : "info",
        duration: 4500,
        position: "bottom-right"
      });
    }
  }
};

const scheduleReconnect = () => {
  if (consumers === 0 || retryTimer) return;
  const delay = Math.min(RECONNECT_BASE_MS * 2 ** retries, RECONNECT_MAX_MS);
  retries += 1;
  retryTimer = setTimeout(() => {
    retryTimer = undefined;
    connect();
  }, delay);
};

const connect = () => {
  if (consumers === 0 || socket) return;
  const token = getToken();
  if (!token) return;

  void createWsTicketApi()
    .then(({ ticket }) => {
      if (consumers === 0) return;
      try {
        socket = new WebSocket(buildWsUrl(ticket));
      } catch {
        scheduleReconnect();
        return;
      }

      socket.onopen = () => {
        connected.value = true;
        retries = 0;
        // 契约要求：重连成功后先对账未读数（hello 也会带一次，双保险）
        void syncUnread();
        heartbeat = setInterval(
          () => socket?.readyState === WebSocket.OPEN && socket.send(JSON.stringify({ type: "ping" })),
          HEARTBEAT_MS
        );
      };

      socket.onmessage = (event) => {
        let envelope: WsEnvelope;
        try {
          envelope = JSON.parse(String(event.data)) as WsEnvelope;
        } catch {
          return;
        }
        handleEnvelope(envelope);
        if (envelope.type !== "pong" && envelope.type !== "hello") {
          notifySubscribers(envelope);
        }
      };

      socket.onclose = () => {
        connected.value = false;
        if (heartbeat) clearInterval(heartbeat);
        heartbeat = undefined;
        socket = null;
        scheduleReconnect();
      };

      socket.onerror = () => socket?.close();
    })
    .catch(() => {
      // 换票失败（未登录/后端不可用）：按退避重试
      scheduleReconnect();
    });
};

export function useNotificationSocket() {
  const markRead = async (item: NotificationItem) => {
    if (item.is_read) return;
    try {
      await markNotificationReadApi(item.id);
      item.is_read = true;
      unread.value = Math.max(0, unread.value - 1);
    } catch {
      // 失败保持未读态，下次刷新纠正
    }
  };

  onMounted(() => {
    consumers += 1;
    if (consumers === 1) {
      refresh();
      connect();
    }
  });

  onBeforeUnmount(() => {
    consumers = Math.max(0, consumers - 1);
    if (consumers === 0) stop();
  });

  return { items, unread, connected, loading, refresh, syncUnread, markRead };
}
