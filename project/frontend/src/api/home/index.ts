/**
 * 工作台首页 API —— 学生 C 端个人看板聚合数据
 * 对接 Rust 后端 GET /me/dashboard（前端 /api/v1/* 经同源代理转发）
 */
import { request } from "@/utils/request.ts";

/** 模考分数点（模拟成绩走势） */
export interface MockScorePoint {
  date: string;
  score: number;
}

/** 待办：待确认的面试邀请 */
export interface InterviewTodo {
  id: string;
  round: number;
  mode: "online" | "onsite";
  scheduled_at: string | null;
  job_title: string | null;
  company: string | null;
}

/** 待办：待回应的 Offer */
export interface OfferTodo {
  id: string;
  position: string;
  salary: string | null;
  expires_at: string | null;
  company: string | null;
}

/** 最近一次霍兰德测评摘要 */
export interface HollandSummary {
  code: string;
  scores: Record<string, unknown>;
  created_at: string;
}

/** 当前备考规划摘要 */
export interface PlanSummary {
  id: string;
  title: string;
  version: number;
  progress: number;
  phase_title: string | null;
}

/** 个人看板聚合（对齐后端 BoardDto） */
export interface StudentBoard {
  targets_total: number;
  targets_preparing: number;
  targets_done: number;
  checkin_days: number;
  mock_scores: MockScorePoint[];
  applications_total: number;
  apps_by_status: Array<[string, number]>;
  interviews_total: number;
  upcoming_interviews: InterviewTodo[];
  offers_total: number;
  offers_pending_count: number;
  offers_pending: OfferTodo[];
  holland: HollandSummary | null;
  plan: PlanSummary | null;
}

/** 首页聚合数据（对齐后端 DashboardDataDto；当前仅消费 board） */
export interface DashboardData {
  board: StudentBoard;
}

/** 获取首页聚合数据 */
export const getDashboardApi = (): Promise<DashboardData> => {
  return request<DashboardData>({ url: "/me/dashboard", method: "get" });
};
