/**
 * 升学猫 AI 对话相关 API —— 对接 Rust 后端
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
  /** 网页来源链接（联网搜索命中时非空） */
  url?: string;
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

/** 执行轨迹节点（SSE node 帧） */
export interface TraceNode {
  node: string;
  label: string;
  status: "start" | "end" | "error";
  elapsed_ms?: number;
  detail?: {
    route?: string;
    reason?: string;
    mode?: string;
    hits?: number;
    provider?: string;
    /** 工具失败但对话继续（降级），detail 汇总字段 */
    degraded?: boolean;
    /** 上下文装配信息：注入字符数与是否截断 */
    chars?: number;
    truncated?: boolean;
  };
}

/** 知识引用（SSE citation 帧，含向量相似度分数） */
export interface ChatCitation {
  chunk_id?: string;
  document_id?: string;
  title: string;
  snippet: string;
  score?: number;
  heading_path?: string;
  category?: string;
  /** 网页来源（category === "web" 时有值）：链接与站点域名 */
  url?: string;
  site?: string;
  /** 院校库来源（category === "school" 时有值）：层级/地域/录取位次与分数 */
  school_id?: string;
  level?: string;
  province?: string;
  city?: string;
  min_rank?: number;
  min_rank_year?: number;
  latest_major?: string;
  latest_exam_type?: string;
  latest_year?: number;
  latest_min_score?: number;
  /** 岗位匹配来源（category === "job"）：匹配分与命中/待补技能 */
  job_id?: string;
  company?: string;
  job_title?: string;
  location?: string;
  salary?: string;
  degree_required?: string;
  deadline?: string;
  job_category?: string;
  match_score?: number;
  hit_skills?: string[];
  missing_skills?: string[];
  /** 个人档案来源（category === "profile"）：画像字段 */
  display_name?: string;
  college?: string;
  major?: string;
  grade?: string;
  class_name?: string;
  gpa?: number;
  goal_direction?: string;
  skills?: string[];
  /** 产出来源的 L2 工具名（profile_context / job_match），可从引用回溯调用 */
  tool?: string;
  scope?: string;
}

/** 院校卡片（SSE schools 帧，AI 检索院校结果） */
export interface SchoolCard {
  id: string;
  name: string;
  level: string;
  province: string | null;
  city: string | null;
  min_rank: number | null;
  min_rank_year: number | null;
  tags: { id: string; name: string; slug: string; color: string }[];
}

/** 一轮回答的执行轨迹（仅实时流产生，历史消息只有 sources） */
export interface ChatTrace {
  intent?: string;
  /** 入口按钮由后端注册表下发（meta 帧），前端不再硬编码 ACTION_LINKS */
  actions?: { label_key: string; path: string }[];
  /** 复杂度分级：L0 直答 / L1 单源 / L2 多源 / L3 循环 */
  tier?: string;
  nodes: TraceNode[];
  citations: ChatCitation[];
}

/** 模型来源（聊天尾巴）：对话供应商 + 检索向量供应商，可能不是同一家 */
export interface ModelBadge {
  provider: string;
  name: string;
  host?: string;
  embedding?: { provider: string; name: string };
}

/** 消息所处相位：思考（执行过程卡片播放中）→ 输出（打字机）→ 完成 */
export type MessagePhase = "thinking" | "typing" | "done";

/** 消息项 */
export interface ChatMessage {
  id: string;
  role: "user" | "assistant";
  content: string;
  sources?: ChatSource[];
  trace?: ChatTrace;
  /** AI 检索到的院校卡片（SSE schools 帧） */
  schools?: SchoolCard[];
  /** 是否仍在流式输出（前端本地状态，用于打字光标） */
  streaming?: boolean;
  /** 呈现相位（前端本地状态）：卡片播放完成前不吐字 */
  phase?: MessagePhase;
  /** 模型来源，历史消息也带（落库在 chat_messages.model） */
  model?: ModelBadge;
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
  /** 智能联网搜索开关（默认开启） */
  web_search?: boolean;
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
  /** 卡片上的动作类型（当前仅 apply_job） */
  action_type?: string;
  /** 卡片 fields 中的岗位 ID，后端会再次校验职位有效性与重复投递 */
  job_id?: string;
}

/** 确认动作结果：取消时 application_id 为 null */
export interface ConfirmActionResult {
  application_id: string | null;
  message: string;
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

/** 候选问题列表（首页空态：4 张卡片 + 4 个胶囊） */
export interface SuggestionsResult {
  items: string[];
}

/**
 * 获取个性化候选问题。
 * `refresh=true` 跳过服务端 3 分钟缓存（「换一批」），强制重新生成。
 */
export const getSuggestionsApi = (refresh = false): Promise<SuggestionsResult> => {
  return request<SuggestionsResult>({
    url: "/ai/suggestions",
    method: "get",
    params: refresh ? { refresh: "true" } : undefined
  });
};

/**
 * 发送消息（SSE 流式接收）
 * 帧类型：{"chunk"} 文本增量、{"meta"/"node"/"citation"} 执行轨迹、{"message"} 收尾、[DONE]
 * onEvent 收到除 chunk/message 之外的所有帧（meta/node/citation），供执行过程卡片消费
 */
export const sendChatMessageApi = (
  params: SendMessageParams,
  onMessage: (chunk: string) => void,
  onDone: (message: ChatMessage) => void,
  onError: (err: Error) => void,
  onEvent?: (frame: Record<string, unknown>) => void
): AbortController => {
  const controller = new AbortController();
  const token = getToken();
  // SSE 流式接收：fetch + ReadableStream 解析 text/event-stream
  fetch("/api/v1/ai/chat/stream", {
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
            const parsed = JSON.parse(data) as Record<string, unknown>;
            if (parsed.chunk) onMessage(parsed.chunk as string);
            else if (parsed.message) onDone(parsed.message as ChatMessage);
            else onEvent?.(parsed);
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

/** 确认/取消待确认动作（后端真实执行业务动作并返回结果） */
export const confirmActionApi = (data: ConfirmActionParams): Promise<ConfirmActionResult> => {
  return request<ConfirmActionResult>({ url: "/ai/confirm", method: "post", data });
};