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

export const adminDashboardApi = {
  get: () => request<AdminDashboardData>({ url: "/admin/dashboard", method: "get" }),
};