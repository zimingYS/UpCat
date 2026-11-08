/**
 * AI 办事顾问相关 API —— 对接 Rust 后端
 * 前端 /api/v1/ai/* 经同源代理转发到后端 /api/v1/ai/*
 */
import { request } from "@/utils/request.ts";
import { getToken } from "@/utils/storage.ts";

/** 会话项 */
export interface ChatSession {
  id: string;
  title: string;
  updated_at: string;
  message_count: number;
}

/** 引用来源 */
export interface ChatSource {
  doc_id: string;
  doc_name: string;
  clause: string;
  page: number;
  snippet: string;
}

/** 待确认动作字段 */
export interface PendingField {
  key: string;
  label: string;
  value: string;
}

/** 待确认动作 */
export interface PendingAction {
  action_type: string;
  action_label: string;
  summary: string;
  fields: PendingField[];
}

/** 消息项 */
export interface ChatMessage {
  id: string;
  role: "user" | "assistant";
  content: string;
  sources?: ChatSource[];
  pending_action?: PendingAction;
  feedback?: "like" | "dislike" | null;
  feedback_reason?: string;
  created_at: string;
}

/** 会话列表返回 */
export interface SessionListResult {
  list: ChatSession[];
  total: number;
}

/** 会话详情返回 */
export interface SessionDetailResult {
  session: ChatSession;
  messages: ChatMessage[];
}

/** 发送消息参数 */
export interface SendMessageParams {
  session_id?: string;
  content: string;
}

/** 反馈参数 */
export interface FeedbackParams {
  message_id: string;
  feedback: "like" | "dislike";
  reason?: string;
}

/** 确认动作参数 */
export interface ConfirmActionParams {
  message_id: string;
  confirmed: boolean;
}

/** 获取会话列表 */
export const getChatSessionsApi = (): Promise<SessionListResult> => {
  return request<SessionListResult>({ url: "/ai/sessions", method: "get" });
};

/** 新建会话 */
export const createChatSessionApi = (title?: string): Promise<ChatSession> => {
  return request<ChatSession>({ url: "/ai/sessions", method: "post", data: { title } });
};

/** 获取会话详情 */
export const getChatSessionDetailApi = (id: string): Promise<SessionDetailResult> => {
  return request<SessionDetailResult>({ url: `/ai/sessions/${id}`, method: "get" });
};

/** 删除会话 */
export const deleteChatSessionApi = (id: string): Promise<void> => {
  return request<void>({ url: `/ai/sessions/${id}`, method: "delete" });
};

/** 清空所有会话 */
export const clearChatSessionsApi = (): Promise<void> => {
  return request<void>({ url: "/ai/sessions", method: "delete" });
};

/**
 * 发送消息（SSE 流式接收）
 * 返回一个可中止的控制器与处理回调
 */
export const sendChatMessageApi = (
  params: SendMessageParams,
  onMessage: (chunk: string) => void,
  onDone: (message: ChatMessage) => void,
  onError: (err: Error) => void
): AbortController => {
  const controller = new AbortController();
  // SSE 走原生 fetch（axios 不支持流式）：baseURL 与鉴权头与 request.ts 保持同一口径。
  const token = getToken();
  const baseUrl = import.meta.env.VITE_WEB_BASE_API || "/api/v1";
  // SSE 流式接收：fetch + ReadableStream 解析 text/event-stream
  fetch(`${baseUrl}/ai/chat/stream`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      Accept: "text/event-stream",
      ...(token ? { Authorization: `Bearer ${token}` } : {})
    },
    body: JSON.stringify(params),
    signal: controller.signal
  })
    .then(async (resp) => {
      if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
      const reader = resp.body?.getReader();
      const decoder = new TextDecoder();
      let buffer = "";
      if (!reader) return;
      while (true) {
        const { done, value } = await reader.read();
        if (done) break;
        buffer += decoder.decode(value, { stream: true });
        const lines = buffer.split("\n");
        buffer = lines.pop() || "";
        for (const line of lines) {
          if (!line.startsWith("data:")) continue;
          const data = line.slice(5).trim();
          if (!data) continue;
          if (data === "[DONE]") return;
          try {
            const parsed = JSON.parse(data);
            if (parsed.chunk) onMessage(parsed.chunk);
            if (parsed.message) onDone(parsed.message);
          } catch {
            /* 忽略非 JSON 心跳行 */
          }
        }
      }
    })
    .catch((err: Error) => {
      if (err.name !== "AbortError") onError(err);
    });
  return controller;
};

/** 提交反馈 */
export const sendFeedbackApi = (data: FeedbackParams): Promise<void> => {
  return request<void>({ url: "/ai/feedback", method: "post", data });
};

/** 确认/取消待确认动作 */
export const confirmActionApi = (data: ConfirmActionParams): Promise<void> => {
  return request<void>({ url: "/ai/confirm", method: "post", data });
};