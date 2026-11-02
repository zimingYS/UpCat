/**
 * 日程/课程相关 API —— 对接 Rust 后端
 * 前端 /api/v1/schedule/* 经同源代理转发到后端 /api/v1/schedule/*
 */
import { request } from "@/utils/request.ts";

/** 课程项 */
export interface CourseItem {
  id: string;
  title: string;
  weekday: number;
  start_period: number;
  end_period: number;
  location: string;
  teacher: string;
  color?: string;
}

/** 今日日程返回 */
export interface TodayScheduleResult {
  date: string;
  courses: CourseItem[];
  events: ScheduleEvent[];
}

/** 日程事件 */
export interface ScheduleEvent {
  id: string;
  title: string;
  start_at: string;
  end_at: string;
  location?: string;
  type: string;
}

/** 周日程查询参数 */
export interface WeekScheduleParams {
  week?: number;
  start_date?: string;
  end_date?: string;
}

/** 周日程返回 */
export interface WeekScheduleResult {
  week: number;
  courses: CourseItem[];
  events: ScheduleEvent[];
}

/** 创建课程参数 */
export interface CreateCourseParams {
  title: string;
  weekday: number;
  start_period: number;
  end_period: number;
  location: string;
  teacher: string;
  color?: string;
}

/** 导入日程参数 */
export interface ImportScheduleParams {
  source: "excel" | "ical" | "json";
  content: string;
  overwrite?: boolean;
}

/** 导入日程返回 */
export interface ImportScheduleResult {
  imported: number;
  skipped: number;
  failed: number;
}

/** 获取今日日程 */
export const getTodayScheduleApi = (): Promise<TodayScheduleResult> => {
  return request<TodayScheduleResult>({ url: "/schedule/today", method: "get" });
};

/** 获取周日程 */
export const getWeekScheduleApi = (params: WeekScheduleParams): Promise<WeekScheduleResult> => {
  return request<WeekScheduleResult>({ url: "/schedule/week", method: "get", params });
};

/** 创建课程 */
export const createCourseApi = (data: CreateCourseParams): Promise<CourseItem> => {
  return request<CourseItem>({ url: "/schedule/courses", method: "post", data });
};

/** 导入日程 */
export const importScheduleApi = (data: ImportScheduleParams): Promise<ImportScheduleResult> => {
  return request<ImportScheduleResult>({ url: "/schedule/import", method: "post", data });
};
/** 删除课程 */
export const deleteCourseApi = (id: string): Promise<void> => {
  return request<void>({ url: `/schedule/courses/${id}`, method: "delete" });
};

/** 导入任务结果 */
export interface ImportJobResult {
  job_id: string;
  status: "pending" | "processing" | "done" | "failed";
  imported: number;
  skipped: number;
  failed: number;
  message?: string;
}

/** 查询导入任务结果 */
export const getImportJobApi = (jobId: string): Promise<ImportJobResult> => {
  return request<ImportJobResult>({ url: `/schedule/import-jobs/${jobId}`, method: "get" });
};