/**
 * useSseEvents —— SSE 事件流解析与分发
 *
 * 与现有 useSseStream 的区别：
 *   现有版本只处理「文本增量 + 结束」，适合纯聊天；
 *   本项目还要消费 node（执行节点）、tool（工具调用）、citation（引用），
 *   必须按 event 名分发，否则所有事件都会掉进同一个回调，执行图无法渲染。
 *
 * 为什么用 fetch 而不是 EventSource：
 *   EventSource 不能带 Authorization 头，也不支持 POST 请求体。
 *   fetch + ReadableStream 两个限制都绕开了。
 *
 * 用法：
 *   const sse = useSseEvents();
 *   sse.start({
 *     url: "/api/v1/ai/chat",
 *     body: { session_id, content },
 *     headers: { Authorization: `Bearer ${token}` },
 *     handlers: {
 *       meta: (d) => (traceId.value = d.trace_id),
 *       node: (d) => graph.enter(d.node, d.status, d.elapsed_ms),
 *       token: (d) => (answer.value += d.text),
 *       citation: (d) => citations.value.push(d),
 *       done: (d) => (usage.value = d.usage),
 *       error: (d) => (errMsg.value = d.message)
 *     }
 *   });
 *   onUnmounted(() => sse.abort());
 */
import { onUnmounted, ref } from "vue";

export interface SseEventMeta {
  event: string;
  id?: string;
}

export type SseHandler = (data: unknown, meta: SseEventMeta) => void;

export interface SseStartOptions {
  url: string;
  body?: unknown;
  headers?: Record<string, string>;
  handlers: Record<string, SseHandler | undefined>;
  signal?: AbortSignal;
  onOpen?: () => void;
  onClose?: () => void;
}

/** 单个 SSE 帧 */
interface SseFrame {
  event: string;
  data: string;
  id?: string;
}

/** 把一段以空行分隔的原始块解析成帧 */
function parseFrame(raw: string): SseFrame | null {
  let event = "message";
  let id: string | undefined;
  const dataLines: string[] = [];

  for (const line of raw.split("\n")) {
    if (!line || line.startsWith(":")) continue; // 注释行即心跳 ": ping"
    const colon = line.indexOf(":");
    const field = colon === -1 ? line : line.slice(0, colon);
    let value = colon === -1 ? "" : line.slice(colon + 1);
    if (value.startsWith(" ")) value = value.slice(1);

    if (field === "event") event = value;
    else if (field === "data") dataLines.push(value);
    else if (field === "id") id = value;
    // retry 字段本项目不用，忽略
  }

  if (dataLines.length === 0) return null;
  return { event, data: dataLines.join("\n"), id };
}

export function useSseEvents() {
  const streaming = ref(false);
  let controller: AbortController | null = null;
  /** 断线续传用：服务端按 Last-Event-ID 之后的 seq 继续推 */
  let lastEventId: string | undefined;
  /** 事件去重：断线重连可能重发同一 seq */
  let lastSeq = -1;

  const abort = (): void => {
    controller?.abort();
    controller = null;
    streaming.value = false;
  };

  const start = async (options: SseStartOptions): Promise<void> => {
    const { url, body, headers = {}, handlers, signal, onOpen, onClose } = options;
    abort();
    controller = new AbortController();
    const ownSignal = controller.signal;
    signal?.addEventListener("abort", () => controller?.abort());

    streaming.value = true;
    const decoder = new TextDecoder("utf-8");
    let buffer = "";

    try {
      const res = await fetch(url, {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          Accept: "text/event-stream",
          ...(lastEventId ? { "Last-Event-ID": lastEventId } : {}),
          ...headers
        },
        body: body === undefined ? undefined : JSON.stringify(body),
        signal: ownSignal
      });

      if (!res.ok || !res.body) {
        const text = await res.text().catch(() => "");
        throw new Error(text || `SSE 连接失败 (${res.status})`);
      }

      onOpen?.();

      const reader = res.body.getReader();
      while (true) {
        const { done, value } = await reader.read();
        if (done) break;

        buffer += decoder.decode(value, { stream: true }).replace(/\r\n/g, "\n");

        let boundary = buffer.indexOf("\n\n");
        while (boundary !== -1) {
          const raw = buffer.slice(0, boundary);
          buffer = buffer.slice(boundary + 2);
          boundary = buffer.indexOf("\n\n");

          const frame = parseFrame(raw);
          if (!frame) continue;
          if (frame.id) lastEventId = frame.id;

          let data: unknown;
          try {
            data = JSON.parse(frame.data);
          } catch {
            // 非 JSON 的 data 按原样透传，避免一个脏帧打断整条流
            data = frame.data;
          }

          const seq = typeof data === "object" && data !== null ? (data as { seq?: number }).seq : undefined;
          if (typeof seq === "number") {
            if (seq <= lastSeq) continue;
            lastSeq = seq;
          }

          handlers[frame.event]?.(data, { event: frame.event, id: frame.id });
        }
      }
    } catch (e) {
      // 主动 abort 不算错误，不往下抛
      if (!(e instanceof DOMException && e.name === "AbortError")) {
        handlers.error?.(
          { message: e instanceof Error ? e.message : "流式请求异常" },
          { event: "error" }
        );
      }
    } finally {
      streaming.value = false;
      onClose?.();
    }
  };

  /** 重置续传指针，开始一轮新对话时调用，否则新会话会被旧 seq 挡掉 */
  const resetCursor = (): void => {
    lastEventId = undefined;
    lastSeq = -1;
  };

  onUnmounted(() => abort());

  return { streaming, start, abort, resetCursor };
}
