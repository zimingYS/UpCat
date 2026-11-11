/**
 * 招聘流转 API —— 管理端投递处理 / 面试与 Offer
 * 对接 Rust 后端 /api/v1/admin/applications|interviews|offers
 */
import { request } from "@/utils/request.ts";

export type ApplicationStatus =
  | "submitted"
  | "screening"
  | "interview"
  | "offer"
  | "accepted"
  | "rejected"
  | "withdrawn";

export interface ApplicationItem {
  id: string;
  job_id: string;
  job_title: string;
  company: string;
  student_id: string;
  student_name: string;
  student_no: string | null;
  major: string | null;
  /** 投递时使用的简历标题；无简历投递为 null */
  resume_title: string | null;
  status: ApplicationStatus;
  cover_letter: string | null;
  /** 最近一次推进的备注 */
  last_remark: string | null;
  created_at: string;
  updated_at: string;
}

export interface ApplicationListResponse {
  items: ApplicationItem[];
  total: number;
  page: number;
  page_size: number;
}

export interface ApplicationListQuery {
  job_id?: string;
  status?: ApplicationStatus | "";
  keyword?: string;
  page?: number;
  page_size?: number;
}

export interface OfferItem {
  id: string;
  application_id: string;
  job_title: string;
  company: string;
  student_name: string;
  position: string | null;
  salary: string | null;
  status: string;
  expires_at: string | null;
  responded_at: string | null;
  created_at: string;
}

export interface InterviewItem {
  id: string;
  application_id: string;
  job_title: string;
  company: string;
  student_name: string;
  round: number;
  scheduled_at: string | null;
  mode: string | null;
  location: string | null;
  meeting_url: string | null;
  status: string;
}

export interface FlowSummary {
  submitted: number;
  screening: number;
  interview: number;
  offer: number;
  accepted: number;
  rejected: number;
}

export const jobFlowApi = {
  /** 学生投递职位（写库，管理员在投递处理页跟进） */
  apply: (data: { job_id: string; resume_id?: string; cover_letter?: string }) =>
    request<string>({ url: "/me/applications", method: "post", data }),
  listApplications: (params: ApplicationListQuery = {}) =>
    request<ApplicationListResponse>({ url: "/admin/applications", method: "get", params }),
  /** 推进投递状态（学生将收到站内通知） */
  updateApplicationStatus: (
    id: string,
    data: { status: Exclude<ApplicationStatus, "submitted" | "withdrawn">; remark?: string }
  ) =>
    request<void>({
      url: `/admin/applications/${id}/status`,
      method: "patch",
      data
    }),
  summary: () => request<FlowSummary>({ url: "/admin/applications/summary", method: "get" }),
  listInterviews: (limit = 50) =>
    request<InterviewItem[]>({ url: "/admin/interviews", method: "get", params: { limit } }),
  listOffers: (limit = 50) =>
    request<OfferItem[]>({ url: "/admin/offers", method: "get", params: { limit } })
};
