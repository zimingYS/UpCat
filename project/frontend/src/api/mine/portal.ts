/**
 * 学生端求职进展与职业测评 API
 * 对接 Rust 后端 /api/v1/me/applications|interviews|offers|holland
 *
 * 身份由后端从认证上下文取，前端不传 student_id，避免越权。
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

export interface MyApplication {
  id: string;
  job_id: string;
  job_title: string;
  company: string;
  /** 公司头像（同公司共享，未设置时为 null） */
  company_logo: string | null;
  status: ApplicationStatus;
  cover_letter: string | null;
  /** 最近一次状态推进的备注 */
  last_remark: string | null;
  created_at: string;
  updated_at: string;
}

export interface MyInterview {
  id: string;
  application_id: string;
  job_title: string;
  company: string;
  /** 公司头像（同公司共享，未设置时为 null） */
  company_logo: string | null;
  round: number;
  scheduled_at: string | null;
  mode: "online" | "onsite" | null;
  location: string | null;
  meeting_url: string | null;
  status: string;
  /** 已提交的改期 / 无法参加原因（null = 无待处理申请） */
  reschedule_note: string | null;
  reschedule_requested_at: string | null;
}

export interface MyOffer {
  id: string;
  application_id: string;
  job_title: string;
  company: string;
  /** 公司头像（同公司共享，未设置时为 null） */
  company_logo: string | null;
  position: string | null;
  salary: string | null;
  status: string;
  expires_at: string | null;
  responded_at: string | null;
  created_at: string;
}

/** RIASEC 六维分数，服务端按降序取前三维计算兴趣代码 */
export interface HollandScores {
  R: number;
  I: number;
  A: number;
  S: number;
  E: number;
  C: number;
}

/** AI 深度解读（后端 /me/holland/report 落库的结构） */
export interface HollandAiReport {
  profile: string;
  strengths: { name: string; evidence: string }[];
  fit_roles: { title: string; match: number; reason: string }[];
  fit_majors: { name: string; reason: string }[];
  development: string[];
  interview_angles: string[];
  risks: string[];
}

export interface HollandResult {
  id: string;
  code: string;
  scores: HollandScores;
  answers: Record<string, number>;
  created_at: string;
  /** 为空表示尚未生成深度解读 */
  ai_report: HollandAiReport | null;
}

export const HOLLAND_KEYS: (keyof HollandScores)[] = ["R", "I", "A", "S", "E", "C"];

/** 每道兴趣陈述的原始作答（0~4），服务端换算为 0~100 的六维分数 */
export type HollandAnswers = Record<keyof HollandScores, number>;

export const listMyApplications = (limit = 50) =>
  request<MyApplication[]>({ url: "/me/applications", method: "get", params: { limit } });

export const listMyInterviews = (limit = 50) =>
  request<MyInterview[]>({ url: "/me/interviews", method: "get", params: { limit } });

export const confirmMyInterview = (id: string) =>
  request<void>({ url: `/me/interviews/${id}/confirm`, method: "post" });

/** 学生撤回投递（仅「已投递 / 初筛中」可撤回，记录保留为「已撤回」） */
export const withdrawMyApplication = (id: string) =>
  request<void>({ url: `/me/applications/${id}/withdraw`, method: "post" });

/** 申请面试改期 / 说明无法参加（原因必填） */
export const rescheduleMyInterview = (id: string, note: string) =>
  request<void>({ url: `/me/interviews/${id}/reschedule`, method: "post", data: { note } });

export const listMyOffers = (limit = 50) =>
  request<MyOffer[]>({ url: "/me/offers", method: "get", params: { limit } });

export const respondMyOffer = (id: string, action: "accept" | "reject") =>
  request<void>({ url: `/me/offers/${id}/respond`, method: "post", data: { action } });

/** 未测评时后端返回 data: null */
export const getMyHolland = () =>
  request<HollandResult | null>({ url: "/me/holland", method: "get" });

export const submitMyHolland = (data: { answers: HollandAnswers; scores: HollandScores }) =>
  request<HollandResult>({ url: "/me/holland", method: "post", data });

/** 为最近一次测评生成 AI 深度解读（模型耗时较长，超时放宽） */
export const generateMyHollandReport = () =>
  request<HollandResult>({ url: "/me/holland/report", method: "post", timeout: 150000 });
