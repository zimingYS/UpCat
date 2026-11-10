/**
 * AI 办事顾问相关 API —— 对接 Rust 后端
 * 前端 /api/v1/assistant/* 经同源代理转发到后端 /api/v1/assistant/*
 *
 * 注意：sendChatMessageApi 为 SSE 流式接口，使用 fetch 直连，
 * 其余接口走统一 request 封装。
 */
import { request } from "@/utils/request.ts";
import { getToken } from "@/utils/storage.ts";

/** 聊天消息角色 */
export type ChatRole = "user" | "assistant" | "system" | "tool";

/** 发送聊天消息参数 */
export interface SendChatMessageParams {
  conversation_id?: string;
  message: string;
  context?: Record<string, any>;
  stream?: boolean;
}

/** 聊天消息 */
export interface ChatMessage {
  id: string;
  conversation_id: string;
  role: ChatRole;
  content: string;
  tool_calls?: any[];
  created_at: string;
}

/** 会话 */
export interface Conversation {
  id: string;
  title: string;
  summary?: string;
  message_count: number;
  last_message_at: string;
  created_at: string;
}

/** 会话消息列表返回 */
export interface ConversationMessagesResult {
  conversation_id: string;
  messages: ChatMessage[];
}

/** 动作确认结果 */
export interface ActionConfirmResult {
  action_id: string;
  status: "confirmed" | "cancelled" | "executed" | "failed";
  result?: any;
  message?: string;
}

/** 反馈参数 */
export interface SendFeedbackParams {
  conversation_id?: string;
  message_id?: string;
  type: "like" | "dislike" | "report";
  reason?: string;
  content?: string;
}

/** 反馈返回 */
export interface FeedbackResult {
  id: string;
  success: boolean;
}

/** SSE 流式事件 */
export interface ChatStreamEvent {
  event: "token" | "tool_call" | "action" | "done" | "error";
  data: any;
}

/**
 * 发送聊天消息（SSE 流式）
 *
 * 用法：
 *   const stream = sendChatMessageApi({ message: "如何请假？" });
 *   for await (const evt of stream) { ... }
 *
 * 内部使用原生 fetch + ReadableStream 解析 SSE，绕过 axios。
 */
export const sendChatMessageApi = (data: SendChatMessageParams): AsyncIterable<ChatStreamEvent> => {
  const baseURL = import.meta.env.VITE_WEB_BASE_API || "/api/v1";
  const token = getToken();

  const iterable: AsyncIterable<ChatStreamEvent> = {
    [Symbol.asyncIterator]() {

      let buffer = "";
      let done = false;
      let reader: ReadableStreamDefaultReader<Uint8Array> | null = null;
      const pending: ChatStreamEvent[] = [];

      const pull: () => Promise<IteratorResult<ChatStreamEvent>> = async () => {
        if (pending.length > 0) {
          return { value: pending.shift()!, done: false };
        }
        if (done) {
          return { value: undefined as any, done: true }; // any: 初始占位，后续由 API 赋值
        }
        if (!reader) {
          const resp = await fetch(`${baseURL}/assistant/chat`, {
            method: "POST",
            headers: {
              "Content-Type": "application/json",
              Accept: "text/event-stream",
              ...(token ? { Authorization: `Bearer ${token}` } : {})
            },
            body: JSON.stringify({ ...data, stream: true })
          });
          if (!resp.ok || !resp.body) {
            done = true;
            return { value: { event: "error", data: { status: resp.status } }, done: false };
          }
          reader = resp.body.getReader();
        }
        const { value, done: streamDone } = await reader.read();
        if (streamDone) {
          done = true;
          return { value: undefined as any, done: true }; // any: 初始占位，后续由 API 赋值
        }
        buffer += new TextDecoder().decode(value);
        const lines = buffer.split("\n");
        buffer = lines.pop() || "";
        let currentEvent = "token";
        for (const line of lines) {
          if (line.startsWith("event:")) {
            currentEvent = line.slice(6).trim();
          } else if (line.startsWith("data:")) {
            const raw = line.slice(5).trim();
            try {
              const parsed = JSON.parse(raw);
              pending.push({ event: currentEvent as ChatStreamEvent["event"], data: parsed });
            } catch {
              pending.push({ event: currentEvent as ChatStreamEvent["event"], data: raw });
            }
          }
        }
        if (pending.length > 0) {
          return { value: pending.shift()!, done: false };
        }
        return pull();
      };

      return { next: pull };
    }
  };


  return iterable;
};

/** 获取会话列表 */
export const getConversationsApi = (): Promise<Conversation[]> => {
  return request<Conversation[]>({ url: "/assistant/conversations", method: "get" });
};

/** 获取会话消息列表 */
export const getConversationMessagesApi = (id: string): Promise<ConversationMessagesResult> => {
  return request<ConversationMessagesResult>({ url: `/assistant/conversations/${id}/messages`, method: "get" });
};

/** 确认动作 */
export const confirmActionApi = (actionId: string): Promise<ActionConfirmResult> => {
  return request<ActionConfirmResult>({ url: `/assistant/actions/${actionId}/confirm`, method: "post" });
};

/** 取消动作 */
export const cancelActionApi = (actionId: string): Promise<ActionConfirmResult> => {
  return request<ActionConfirmResult>({ url: `/assistant/actions/${actionId}/cancel`, method: "post" });
};

/** 提交反馈 */
export const sendFeedbackApi = (data: SendFeedbackParams): Promise<FeedbackResult> => {
  return request<FeedbackResult>({ url: "/assistant/feedback", method: "post", data });
};