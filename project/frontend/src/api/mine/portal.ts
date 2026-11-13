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
  round: number;
  scheduled_at: string | null;
  mode: "online" | "onsite" | null;
  location: string | null;
  meeting_url: string | null;
  status: string;
}

export interface MyOffer {
  id: string;
  application_id: string;
  job_title: string;
  company: string;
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

export interface HollandResult {
  id: string;
  code: string;
  scores: HollandScores;
  answers: Record<string, number>;
  created_at: string;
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

export const listMyOffers = (limit = 50) =>
  request<MyOffer[]>({ url: "/me/offers", method: "get", params: { limit } });

export const respondMyOffer = (id: string, action: "accept" | "reject") =>
  request<void>({ url: `/me/offers/${id}/respond`, method: "post", data: { action } });

/** 未测评时后端返回 data: null */
export const getMyHolland = () =>
  request<HollandResult | null>({ url: "/me/holland", method: "get" });

export const submitMyHolland = (data: { answers: HollandAnswers; scores: HollandScores }) =>
  request<HollandResult>({ url: "/me/holland", method: "post", data });
