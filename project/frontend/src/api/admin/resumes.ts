/**
 * 简历审核 API —— 管理端列表/详情/审核
 * 对接 Rust 后端 /api/v1/admin/resumes/*
 */
import { request } from "@/utils/request.ts";

export type ResumeStatus = "draft" | "pending" | "approved" | "needs_revision";

/** 结构化正文：`{ sections: [{ title, items[] }] }` */
export interface ResumeSection {
  title: string;
  items: string[];
}

export interface ResumeItem {
  id: string;
  student_id: string;
  student_name: string;
  student_no: string | null;
  major: string | null;
  grade: string | null;
  title: string;
  status: ResumeStatus;
  is_primary: boolean;
  /** online / upload */
  source: string;
  template: string;
  version: number;
  content: { sections?: ResumeSection[] };
  created_at: string;
  /** 最后更新时间，当前页面作为「提交时间」展示 */
  updated_at: string;
  review_round: number | null;
  review_verdict: string | null;
  review_comment: string | null;
  reviewer_name: string | null;
  reviewed_at: string | null;
}

export interface ResumeListResponse {
  items: ResumeItem[];
  total: number;
  page: number;
  page_size: number;
}

export interface ResumeStats {
  total: number;
  pending: number;
  approved: number;
  needs_revision: number;
  draft: number;
}

export interface ResumeListQuery {
  keyword?: string;
  status?: string;
  page?: number;
  page_size?: number;
}

export interface ReviewEntry {
  round: number;
  verdict: string;
  comment: string;
  reviewer_name: string;
  created_at: string;
}

export const resumeApi = {
  list: (params: ResumeListQuery) =>
    request<ResumeListResponse>({ url: "/admin/resumes", method: "get", params }),
  stats: () => request<ResumeStats>({ url: "/admin/resumes/stats", method: "get" }),
  get: (id: string) => request<ResumeItem>({ url: `/admin/resumes/${id}`, method: "get" }),
  reviews: (id: string) =>
    request<ReviewEntry[]>({ url: `/admin/resumes/${id}/reviews`, method: "get" }),
  review: (id: string, verdict: "approved" | "needs_revision", comment: string) =>
    request<ResumeItem>({
      url: `/admin/resumes/${id}/review`,
      method: "post",
      data: { verdict, comment }
    })
};
