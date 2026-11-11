/**
 * API Key 管理 —— 管理端
 * 对接 Rust 后端 /api/v1/admin/api-keys/*
 *
 * 管理端在「运行监控」页面维护 AI 模型供应商密钥与余额变动日志。
 */
import { request } from "@/utils/request.ts";

export type ApiKeyStatus = "active" | "error" | "exhausted";
export type BalanceChangeType = "consume" | "recharge" | "alert";

export interface ApiKey {
  id: string;
  provider: string;
  /** 脱敏密钥（sk-****...a3f2） */
  masked_key: string;
  status: ApiKeyStatus;
  /** 当前余额（元）；`balance_checked_at` 为 null 时该值不可信 */
  balance: number;
  /** 最近一次成功查询余额的时间；null = 从未查过 */
  balance_checked_at: string | null;
  remark: string | null;
  /** 用途标签（对话 / 向量化 / 联网搜索）；空 = 与当前运行配置不匹配，不会被调用 */
  usages: string[];
  created_at: string;
  updated_at: string;
}

export interface BalanceLog {
  id: string;
  api_key_id: string;
  provider: string;
  change_type: BalanceChangeType;
  /** 变动金额（消耗为负、充值为正、告警为 0） */
  delta: number;
  /** 变动后余额 */
  balance_after: number;
  remark: string | null;
  created_at: string;
}

export interface BalanceLogListQuery {
  page?: number;
  page_size?: number;
}

export interface BalanceLogListResponse {
  items: BalanceLog[];
  total: number;
  page: number;
  page_size: number;
}

/** 运行时密钥槽位（对话 / 向量化 / 联网搜索恒定三条，未配置也返回） */
export interface ApiKeySlot {
  kind: "llm" | "embedding" | "search";
  usage: "对话" | "向量化" | "联网搜索";
  /** 期望的供应商名（填 Key 时建议直接用这个） */
  provider_hint: string;
  /** 该链路当前配置的服务地址（联网搜索为 null） */
  base_url: string | null;
  has_key: boolean;
  provider: string | null;
  masked_key: string | null;
}

export interface ClearBalanceLogsResponse {
  deleted: number;
}

/** 明文密钥（管理员点击「查看」时单条获取，后端会写审计） */
export interface RevealedKey {
  id: string;
  provider: string;
  key: string;
}

/** 余额刷新结果：warning 非空表示供应商不提供查询接口或查询失败 */export interface RefreshBalanceResult {
  key: ApiKey;
  warning: string | null;
}

/** Python 服务内网令牌状态 */
export interface InternalTokenInfo {
  masked: string;
  configured: boolean;
  active: boolean;
  last_checked_at: string;
  ai_service_reachable: boolean;
}

export interface CreateApiKeyBody {
  provider: string;
  full_key: string;
  remark?: string;
}

export interface UpdateApiKeyBody {
  provider?: string;
  full_key?: string;
  status?: ApiKeyStatus;
  remark?: string;
}

export const apiKeyApi = {
  list: () => request<ApiKey[]>({ url: "/admin/api-keys", method: "get" }),
  /** 三个功能槽位（对话 / 向量化 / 联网搜索恒定返回，未配置也在） */
  slots: () => request<ApiKeySlot[]>({ url: "/admin/api-keys/slots", method: "get" }),
  create: (body: CreateApiKeyBody) =>
    request<ApiKey>({ url: "/admin/api-keys", method: "post", data: body }),
  update: (id: string, body: UpdateApiKeyBody) =>
    request<ApiKey>({ url: `/admin/api-keys/${id}`, method: "patch", data: body }),
  /** 查看明文密钥（管理员，后端写审计日志） */
  reveal: (id: string) =>
    request<RevealedKey>({ url: `/admin/api-keys/${id}/secret`, method: "get" }),
  delete: (id: string) => request<void>({ url: `/admin/api-keys/${id}`, method: "delete" }),
  refresh: (id: string) =>
    request<RefreshBalanceResult>({ url: `/admin/api-keys/${id}/refresh`, method: "post" }),
  balanceLogs: (params?: BalanceLogListQuery) =>
    request<BalanceLogListResponse>({ url: "/admin/api-keys/balance-logs", method: "get", params }),
  deleteBalanceLog: (id: string) =>
    request<void>({ url: `/admin/api-keys/balance-logs/${id}`, method: "delete" }),
  clearBalanceLogs: () =>
    request<ClearBalanceLogsResponse>({ url: "/admin/api-keys/balance-logs", method: "delete" }),
  internalToken: () =>
    request<InternalTokenInfo>({ url: "/admin/api-keys/internal-token", method: "get" })
};