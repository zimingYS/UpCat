/**
 * 工作台首页 API —— 学生 C 端聚合数据
 * 对接 Rust 后端 /api/v1/home/*（dev 环境由 mock 拦截，生产走同源代理）
 */
import { request } from "@/utils/request.ts";

/** 今日课表课程项 */
export interface ScheduleCourse {
  id: string;
  name: string;
  teacher: string;
  classroom: string;
  start_time: string;
  end_time: string;
  periods: string;
}

/** 待办数量统计 */
export interface TodoCount {
  checklist_pending: number;
  ticket_pending_confirm: number;
}

/** 报修概览统计 */
export interface RepairOverview {
  pending: number;
  processing: number;
  wait_confirm: number;
}

/** 校园通知 */
export interface NoticeItem {
  id: string;
  title: string;
  published_at: string;
}

/** 欢迎信息 */
export interface WelcomeInfo {
  date: string;
  semester: string;
  week: string;
}

/** 获取欢迎信息（日期/学期/周次） */
export const getWelcomeInfoApi = (): Promise<WelcomeInfo> => {
  return request<WelcomeInfo>({ url: "/home/welcome", method: "get" });
};

/** 获取今日课表 */
export const getTodayScheduleApi = (): Promise<ScheduleCourse[]> => {
  return request<ScheduleCourse[]>({ url: "/home/today-schedule", method: "get" });
};

/** 获取待办数量统计 */
export const getTodoCountApi = (): Promise<TodoCount> => {
  return request<TodoCount>({ url: "/home/todo-count", method: "get" });
};

/** 获取报修概览统计 */
export const getRepairOverviewApi = (): Promise<RepairOverview> => {
  return request<RepairOverview>({ url: "/home/repair-overview", method: "get" });
};

/** 获取最新校园通知 */
export const getLatestNoticesApi = (): Promise<NoticeItem[]> => {
  return request<NoticeItem[]>({ url: "/home/latest-notices", method: "get" });
};