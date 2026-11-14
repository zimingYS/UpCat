/**
 * 招聘流转 API —— 教师端 / 管理端的投递处理与面试 Offer
 *
 * 同一套接口两种基址：管理员走 `/admin/*`（全站），教师走 `/teacher/*`
 * （后端按登录人把范围收窄到本人发布的职位）。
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
  /** 公司头像（同公司共享） */
  company_logo: string | null;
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
  /** 公司头像（同公司共享） */
  company_logo: string | null;
  student_name: string;
  round: number;
  scheduled_at: string | null;
  mode: string | null;
  location: string | null;
  meeting_url: string | null;
  status: string;
  /** 学生提交的改期 / 无法参加原因（null = 无待处理申请） */
  reschedule_note: string | null;
  reschedule_requested_at: string | null;
}

export interface FlowSummary {
  submitted: number;
  screening: number;
  interview: number;
  offer: number;
  accepted: number;
  rejected: number;
  /** 学生主动撤回（统计剔除，不占用漏斗） */
  withdrawn: number;
}

/** 处理面试改期申请的入参 */
export interface ResolveReschedulePayload {
  /** reschedule = 改到新时间；keep = 维持原时间、驳回申请 */
  action: "reschedule" | "keep";
  /** 新的面试时间（ISO 8601，action = reschedule 时必填） */
  scheduled_at?: string | null;
  /** 给学生的说明（可选） */
  note?: string | null;
}

/** 流转接口作用域：管理员 = 全站，教师 = 本人发布职位 */
export type FlowScope = "admin" | "teacher";

const baseOf = (scope: FlowScope): string =>
  scope === "teacher" ? "/teacher" : "/admin";

export const jobFlowApi = {
  /** 学生投递职位（写库，教师在投递处理页跟进） */
  apply: (data: { job_id: string; resume_id?: string; cover_letter?: string }) =>
    request<string>({ url: "/me/applications", method: "post", data }),
  listApplications: (params: ApplicationListQuery = {}, scope: FlowScope = "admin") =>
    request<ApplicationListResponse>({
      url: `${baseOf(scope)}/applications`,
      method: "get",
      params
    }),
  /** 推进投递状态（学生将收到站内通知） */
  updateApplicationStatus: (
    id: string,
    data: { status: Exclude<ApplicationStatus, "submitted" | "withdrawn">; remark?: string },
    scope: FlowScope = "admin"
  ) =>
    request<void>({
      url: `${baseOf(scope)}/applications/${id}/status`,
      method: "patch",
      data
    }),
  summary: (scope: FlowScope = "admin") =>
    request<FlowSummary>({ url: `${baseOf(scope)}/applications/summary`, method: "get" }),
  listInterviews: (limit = 50, scope: FlowScope = "admin") =>
    request<InterviewItem[]>({
      url: `${baseOf(scope)}/interviews`,
      method: "get",
      params: { limit }
    }),
  listOffers: (limit = 50, scope: FlowScope = "admin") =>
    request<OfferItem[]>({
      url: `${baseOf(scope)}/offers`,
      method: "get",
      params: { limit }
    }),
  /** 处理学生的面试改期申请（改到新时间 / 维持原时间） */
  resolveReschedule: (id: string, data: ResolveReschedulePayload, scope: FlowScope = "admin") =>
    request<void>({
      url: `${baseOf(scope)}/interviews/${id}/reschedule`,
      method: "patch",
      data
    })
};
