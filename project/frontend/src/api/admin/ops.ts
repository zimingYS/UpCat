/**
 * 平台运维 API —— 服务健康、缓存管理、系统信息
 * 对接 Rust 后端 /api/v1/admin/health、/admin/cache/keys、/admin/system/info
 */
import { request } from "@/utils/request.ts";

export type ProbeStatus = "ok" | "degraded" | "down" | "disabled";

export interface ProbeItem {
  name: string;
  status: ProbeStatus;
  /** 探测耗时（毫秒） */
  latency_ms: number | null;
  detail: string;
}

export interface AdminHealth {
  status: "ok" | "degraded";
  probes: ProbeItem[];
  checked_at: string;
}

export interface CacheKeyItem {
  key: string;
  ttl: number;
  bytes: number;
}

export interface CacheGroup {
  group: string;
  count: number;
  bytes: number;
}

export interface CacheKeysResponse {
  pattern: string;
  items: CacheKeyItem[];
  groups: CacheGroup[];
  total_bytes: number;
  cache_available: boolean;
}

export interface PurgeResult {
  pattern: string;
  deleted: number;
}

export interface SystemInfo {
  service: string;
  version: string;
  env: string;
  started_at: string;
  uptime_seconds: number;
  pid: number;
  database_version: string | null;
  redis_version: string | null;
  ws_subscribers: number;
  cache_enabled: boolean;
  cache_ttl_seconds: number;
  ai_configured: boolean;
  ai_provider: string;
  ai_chat_model: string;
  ai_embedding_model: string;
  ingestion_worker_enabled: boolean;
}

export const opsApi = {
  health: () => request<AdminHealth>({ url: "/admin/health", method: "get" }),
  cacheKeys: (params: { pattern?: string; limit?: number }) =>
    request<CacheKeysResponse>({ url: "/admin/cache/keys", method: "get", params }),
  purgeCache: (pattern: string) =>
    request<PurgeResult>({ url: "/admin/cache/keys", method: "delete", params: { pattern } }),
  systemInfo: () => request<SystemInfo>({ url: "/admin/system/info", method: "get" })
};
