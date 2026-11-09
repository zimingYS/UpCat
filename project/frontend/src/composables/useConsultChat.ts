/**
 * useConsultChat —— 师生咨询页共享逻辑（学生端 `/consult` 与教师端 `/teacher/chat` 复用）
 *
 * 数据来源全部是真实接口（`api/consultation.ts`）：
 * - 列表：`GET /chat/sessions`
 * - 详情：`GET /chat/sessions/{id}`（读取即推进本人已读水位）
 * - 发送：`POST /chat/messages`
 *
 * 实时性：订阅 `useNotificationSocket` 的 `chat.message`。
 * 事件只带预览不带正文，因此命中当前会话时重拉一次详情（消息量小，换来「不丢不重」）。
 */
import { computed, onBeforeUnmount, ref } from "vue";
import userStore from "@/stores/modules/user.ts";
import {
  closeConsultSessionApi,
  createConsultSessionApi,
  getConsultSessionApi,
  listConsultSessionsApi,
  listConsultTeachersApi,
  sendConsultMessageApi,
  type ConsultationDetail,
  type ConsultationMessage,
  type ConsultationSession,
  type TeacherOption
} from "@/api/consultation.ts";
import { setActiveChatSession, subscribeRealtime } from "@/composables/useNotificationSocket.ts";

/** 会话列表项的最后一条消息预览长度（与后端 left(body,120) 对齐）。 */
const PREVIEW_LIMIT = 120;

export function useConsultChat() {
  const store = userStore();
  const myId = computed(() => store.userId);

  const sessions = ref<ConsultationSession[]>([]);
  const teachers = ref<TeacherOption[]>([]);
  const activeId = ref("");
  const detail = ref<ConsultationDetail | null>(null);
  const draft = ref("");
  const listLoading = ref(false);
  const messageLoading = ref(false);
  const sending = ref(false);

  const messages = computed<ConsultationMessage[]>(() => detail.value?.messages ?? []);
  const activeSession = computed<ConsultationSession | null>(() => detail.value?.session ?? null);
  /** 所有会话未读之和（侧边栏角标用） */
  const unreadTotal = computed(() => sessions.value.reduce((sum, item) => sum + item.unread, 0));

  const isMine = (message: ConsultationMessage): boolean => message.sender_id === myId.value;

  /** 拉会话列表；`silent` 用于实时事件触发的后台刷新，不闪 loading。 */
  const loadSessions = async (silent = false): Promise<void> => {
    if (!silent) listLoading.value = true;
    try {
      sessions.value = await listConsultSessionsApi();
    } catch {
      // 错误提示由 request 拦截器统一处理
    } finally {
      if (!silent) listLoading.value = false;
    }
  };

  const loadTeachers = async (): Promise<void> => {
    try {
      teachers.value = await listConsultTeachersApi();
    } catch {
      // 同上
    }
  };

  /** 拉会话详情并标记为「正在查看」。 */
  const selectSession = async (id: string, silent = false): Promise<void> => {
    activeId.value = id;
    setActiveChatSession(id);
    if (!silent) messageLoading.value = true;
    try {
      detail.value = await getConsultSessionApi(id);
      // 已读水位已被后端推进，本地同步清掉红点
      const item = sessions.value.find((row) => row.id === id);
      if (item) item.unread = 0;
    } catch {
      detail.value = null;
    } finally {
      if (!silent) messageLoading.value = false;
    }
  };

  /** 首屏：拉列表并默认打开第一个会话。 */
  const init = async (): Promise<void> => {
    await loadSessions();
    const first = sessions.value[0];
    if (first && !activeId.value) {
      await selectSession(first.id);
    }
  };

  const send = async (): Promise<void> => {
    const text = draft.value.trim();
    if (!text || !activeId.value || sending.value) return;
    sending.value = true;
    try {
      const message = await sendConsultMessageApi({ session_id: activeId.value, body: text });
      draft.value = "";
      if (detail.value && detail.value.session.id === message.consultation_id) {
        detail.value.messages.push(message);
      }
      // 列表项同步「最后一条」，避免等下次刷新才更新
      const item = sessions.value.find((row) => row.id === message.consultation_id);
      if (item) {
        item.last_message_at = message.created_at;
        item.last_message_preview = text.slice(0, PREVIEW_LIMIT);
        item.status = "open";
      }
    } catch {
      // 失败保留草稿，用户可直接重试
    } finally {
      sending.value = false;
    }
  };

  /** 学生发起咨询：后端对「同教师已有 open 会话」做复用。 */
  const createSession = async (teacherId: string, subject?: string): Promise<boolean> => {
    try {
      const { id } = await createConsultSessionApi({ teacher_id: teacherId, subject });
      await loadSessions();
      await selectSession(id);
      return true;
    } catch {
      return false;
    }
  };

  const closeSession = async (): Promise<boolean> => {
    if (!activeId.value) return false;
    try {
      await closeConsultSessionApi(activeId.value);
      const item = sessions.value.find((row) => row.id === activeId.value);
      if (item) item.status = "closed";
      if (detail.value) detail.value.session.status = "closed";
      return true;
    } catch {
      return false;
    }
  };

  // 实时事件：命中当前会话拉详情，否则只刷新列表（未读角标随之更新）
  const unsubscribe = subscribeRealtime((envelope) => {
    if (envelope.type !== "chat.message") return;
    const sessionId =
      typeof envelope.payload?.session_id === "string" ? envelope.payload.session_id : "";
    if (!sessionId) return;
    if (sessionId === activeId.value) {
      void selectSession(sessionId, true);
    } else {
      void loadSessions(true);
    }
  });

  onBeforeUnmount(() => {
    unsubscribe();
    setActiveChatSession(null);
  });

  return {
    myId,
    sessions,
    teachers,
    activeId,
    detail,
    messages,
    activeSession,
    draft,
    listLoading,
    messageLoading,
    sending,
    unreadTotal,
    isMine,
    init,
    loadSessions,
    loadTeachers,
    selectSession,
    send,
    createSession,
    closeSession
  };
}

/** 会话列表的时间：今天显示 HH:mm，今年其他日期 MM-DD，跨年带年份。 */
export function formatChatTime(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return "";
  const now = new Date();
  const hhmm = `${String(date.getHours()).padStart(2, "0")}:${String(date.getMinutes()).padStart(2, "0")}`;
  const sameDay =
    date.getFullYear() === now.getFullYear() &&
    date.getMonth() === now.getMonth() &&
    date.getDate() === now.getDate();
  if (sameDay) return hhmm;
  const mmdd = `${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`;
  return date.getFullYear() === now.getFullYear() ? mmdd : `${date.getFullYear()}-${mmdd}`;
}
