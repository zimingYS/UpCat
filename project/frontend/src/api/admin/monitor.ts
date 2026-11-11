/**
 * 智能体运行记录 API —— 管理端
 * 对接 Rust 后端 /api/v1/admin/agent-runs/*
 *
 * 数据由 AI 引擎写入；引擎未接入时 `total` 为 0 属于真实状态。
 */
import { request } from "@/utils/request.ts";

export type AgentRunStatus = "running" | "success" | "failed";

export interface AgentRunItem {
  id: string;
  session_id: string | null;
  thread_id: string | null;
  user_id: string | null;
  user_name: string | null;
  intent: string | null;
  graph_version: string | null;
  total_tokens: number;
  total_cost_ms: number;
  status: AgentRunStatus;
  created_at: string;
}

export interface NodeEvent {
  node: string;
  /** 引擎写入的中文节点名（如「意图识别」）；旧数据可能缺失 */
  label?: string | null;
  status: string;
  cost_ms: number;
  detail: string | null;
}

export interface AgentRunDetail extends AgentRunItem {
  events: NodeEvent[];
  node_stats: unknown;
}

export interface AgentRunListResponse {
  items: AgentRunItem[];
  total: number;
  page: number;
  page_size: number;
}

export interface IntentCount {
  name: string;
  count: number;
}

export interface AgentRunStats {
  total: number;
  success: number;
  failed: number;
  running: number;
  avg_cost_ms: number;
  total_tokens: number;
  intents: IntentCount[];
  /** AI 引擎是否已配置（未配置时页面提示接入后自动产生数据） */
  engine_configured: boolean;
}

export interface AgentRunListQuery {
  status?: string;
  page?: number;
  page_size?: number;
}

export interface ClearRunsResponse {
  deleted: number;
}

export const agentRunApi = {
  list: (params: AgentRunListQuery) =>
    request<AgentRunListResponse>({ url: "/admin/agent-runs", method: "get", params }),
  stats: () => request<AgentRunStats>({ url: "/admin/agent-runs/stats", method: "get" }),
  get: (id: string) => request<AgentRunDetail>({ url: `/admin/agent-runs/${id}`, method: "get" }),
  delete: (id: string) =>
    request<void>({ url: `/admin/agent-runs/${id}`, method: "delete" }),
  clear: (status?: string) =>
    request<ClearRunsResponse>({
      url: "/admin/agent-runs",
      method: "delete",
      params: status ? { status } : undefined
    })
};
