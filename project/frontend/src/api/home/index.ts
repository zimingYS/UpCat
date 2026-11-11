/**
 * 工作台首页 API —— 学生 C 端聚合数据
 * 对接 Rust 后端已实现端点：GET /me/dashboard（聚合）+ GET /schedule/today（日期/学期/周次）
 * 前端 /api/v1/* 经同源代理转发到后端
 */
import { request } from "@/utils/request.ts";

/** 今日课表课程项（对齐后端 CourseItemDto） */
export interface ScheduleCourse {
  id: string;
  course_name: string;
  weekday: number;
  start_section: number;
  end_section: number;
  start_time: string;
  end_time: string;
  classroom?: string | null;
  teacher?: string | null;
  week_type: string;
}

/** 学期引用（对齐后端 SemesterRefDto） */
export interface SemesterRef {
  id: string;
  name: string;
}

/** 待办数量统计（对齐后端 TodoSummaryDto；个人清单未实现，固定 0） */
export interface TodoCount {
  incomplete_checklist_items: number;
}

/** 报修概览统计（对齐后端 RepairSummaryDto） */
export interface RepairOverview {
  submitted: number;
  processing: number;
  pending_confirmation: number;
}

/** 首页个人摘要（对齐后端 DashboardProfileDto） */
export interface DashboardProfile {
  display_name?: string | null;
  school_name?: string | null;
}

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

/** 首页聚合数据（对齐后端 DashboardDataDto） */
export interface DashboardData {
  profile: DashboardProfile;
  today_schedule: ScheduleCourse[];
  todo_summary: TodoCount;
  repair_summary: RepairOverview;
  /** 未实现模块占位：公告未读数量，固定 0 */
  unread_announcement_count: number;
  /** 未实现模块占位：最近公告，固定空数组 */
  recent_announcements: Array<Record<string, unknown>>;
  /** 个人看板聚合（个人看板页全部卡片数据源） */
  board: StudentBoard;
}

/** 欢迎信息（由 /schedule/today 响应组装：日期/学期/周次） */
export interface WelcomeInfo {
  date: string;
  semester: string;
  week: string;
}

/** 获取首页聚合数据 */
export const getDashboardApi = (): Promise<DashboardData> => {
  return request<DashboardData>({ url: "/me/dashboard", method: "get" });
};

/** 获取欢迎信息（日期/学期/周次，取自 /schedule/today） */
export const getWelcomeInfoApi = (): Promise<WelcomeInfo> => {
  return request<{ date: string; teaching_week: number; semester: SemesterRef }>({
    url: "/schedule/today",
    method: "get"
  }).then((res) => ({
    date: res.date,
    semester: res.semester?.name ?? "",
    week: `第 ${res.teaching_week} 周`
  }));
};
