/**
 * 管理端大盘 API —— 对接 Rust 后端
 *
 * 两个接口的分工：
 * - `/admin/dashboard`：知识库口径的旧聚合（保留兼容，`admin/knowledge` 等已有调用）
 * - `/admin/overview`：**大盘页专用**，账号 / 职位 / 知识库 / 投递四组实时聚合 + 趋势 + 类目分布
 */
import { request } from "@/utils/request.ts";

export interface AdminDashboardStats {
  doc_total: number;
  chunk_count: number;
  pending_review: number;
  qa_count: number;
  pending_repair: number;
  processing_repair: number;
}

export interface AdminRecentDoc {
  id: string;
  title: string;
  publish_status: string;
  created_at: string;
}

export interface AdminRecentRepair {
  id: string;
  ticket_no: string;
  status: string;
  created_at: string;
}

export interface AdminDashboardData {
  stats: AdminDashboardStats;
  recent_documents: AdminRecentDoc[];
  recent_repairs: AdminRecentRepair[];
}

// ---- 大盘（/admin/overview） ----

export interface OverviewUserStats {
  total: number;
  students: number;
  teachers: number;
  admins: number;
  active: number;
}

export interface OverviewJobStats {
  total: number;
  published: number;
  draft: number;
  closed: number;
}

export interface OverviewKnowledgeStats {
  documents: number;
  chunks: number;
  pending_review: number;
  embedded_chunks: number;
}

export interface OverviewApplicationStats {
  total: number;
  submitted: number;
  screening: number;
  interview: number;
  offer: number;
}

export interface OverviewTrendPoint {
  month: string;
  users: number;
  jobs: number;
}

export interface OverviewCategoryCount {
  name: string;
  count: number;
}

export interface OverviewRecentDoc {
  id: string;
  title: string;
  publish_status: string;
  created_at: string;
}

export interface AdminOverview {
  users: OverviewUserStats;
  jobs: OverviewJobStats;
  knowledge: OverviewKnowledgeStats;
  applications: OverviewApplicationStats;
  trend: OverviewTrendPoint[];
  job_categories: OverviewCategoryCount[];
  recent_documents: OverviewRecentDoc[];
}

export const adminDashboardApi = {
  get: () => request<AdminDashboardData>({ url: "/admin/dashboard", method: "get" })
};

export const adminOverviewApi = {
  get: () => request<AdminOverview>({ url: "/admin/overview", method: "get" })
};
