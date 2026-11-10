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
  /** 当前余额（元） */
  balance: number;
  remark: string | null;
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
  create: (body: CreateApiKeyBody) =>
    request<ApiKey>({ url: "/admin/api-keys", method: "post", data: body }),
  update: (id: string, body: UpdateApiKeyBody) =>
    request<ApiKey>({ url: `/admin/api-keys/${id}`, method: "patch", data: body }),
  delete: (id: string) => request<void>({ url: `/admin/api-keys/${id}`, method: "delete" }),
  refresh: (id: string) =>
    request<ApiKey>({ url: `/admin/api-keys/${id}/refresh`, method: "post" }),
  balanceLogs: () => request<BalanceLog[]>({ url: "/admin/api-keys/balance-logs", method: "get" })
};