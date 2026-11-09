/**
 * AI 分析报告 API —— 管理端列表/详情/生成/删除
 * 对接 Rust 后端 /api/v1/admin/reports/*
 *
 * 生成接口当前同步返回（rule 引擎：聚合 + 模板），
 * 接入大模型后仍复用同一接口，靠 `status` 字段区分是否还在生成。
 */
import { request } from "@/utils/request.ts";

export type ReportStatus = "pending" | "running" | "done" | "failed";
export type ReportKind = "employment" | "ability" | "market";
export type ReportScope = "platform" | "grade" | "class" | "major";

export interface ReportMetrics {
  overview?: {
    users?: { total?: number; students?: number; teachers?: number; admins?: number; active?: number };
    jobs?: { total?: number; published?: number; draft?: number; closed?: number };
    knowledge?: { documents?: number; chunks?: number; pending_review?: number; embedded_chunks?: number };
    applications?: { total?: number; submitted?: number; screening?: number; interview?: number; offer?: number };
    job_categories?: { name: string; count: number }[];
  };
  resumes?: { total?: number; pending?: number; approved?: number; needs_revision?: number; draft?: number };
}

export interface ReportItem {
  id: string;
  title: string;
  kind: ReportKind;
  scope: ReportScope;
  scope_value: string | null;
  status: ReportStatus;
  /** rule（聚合模板）/ llm（大模型） */
  engine: string;
  summary: string;
  /** Markdown 正文 */
  content: string;
  metrics: ReportMetrics;
  error: string | null;
  created_at: string;
  finished_at: string | null;
}

export interface ReportListResponse {
  items: ReportItem[];
  total: number;
  page: number;
  page_size: number;
}

export interface ReportStats {
  total: number;
  done: number;
  running: number;
  failed: number;
}

export interface ReportListQuery {
  keyword?: string;
  status?: string;
  kind?: string;
  page?: number;
  page_size?: number;
}

export interface GenerateReportPayload {
  title: string;
  kind?: ReportKind;
  scope?: ReportScope;
  scope_value?: string;
}

export const reportApi = {
  list: (params: ReportListQuery) =>
    request<ReportListResponse>({ url: "/admin/reports", method: "get", params }),
  stats: () => request<ReportStats>({ url: "/admin/reports/stats", method: "get" }),
  get: (id: string) => request<ReportItem>({ url: `/admin/reports/${id}`, method: "get" }),
  generate: (data: GenerateReportPayload) =>
    request<ReportItem>({ url: "/admin/reports/generate", method: "post", data }),
  remove: (id: string) => request<void>({ url: `/admin/reports/${id}`, method: "delete" })
};
