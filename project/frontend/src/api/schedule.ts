/**
 * 课表相关 API —— 对接 Rust 后端已实现端点
 * 已实现：GET /schedule/today、GET /schedule/week、GET /semesters/current
 * 未实现（后端无路由，保留契约路径待对接）：POST /schedule/courses、DELETE /schedule/courses/{id}、
 *   POST /schedule/import、GET /schedule/import-jobs/{id}
 */
import { request } from "@/utils/request.ts";

/** 课程项（对齐后端 CourseItemDto；weekday 1-7，1 为周一） */
export interface CourseItem {
  id: string;
  course_name: string;
  weekday: number;
  start_section: number;
  end_section: number;
  start_time: string;
  end_time: string;
  classroom: string | null;
  teacher: string | null;
  week_type: string;
}

/** 学期引用（对齐后端 SemesterRefDto） */
export interface SemesterRef {
  id: string;
  name: string;
}

/** 今日课表返回（对齐后端 TodayDataDto） */
export interface TodayScheduleResult {
  date: string;
  teaching_week: number;
  semester: SemesterRef;
  courses: CourseItem[];
}

/** 周课表查询参数（对齐后端 WeekQuery） */
export interface WeekScheduleParams {
  week_start?: string;
  semester_id?: string;
  week_type?: "every" | "odd" | "even";
}

/** 周课表返回（对齐后端 WeekDataDto） */
export interface WeekScheduleResult {
  semester: SemesterRef;
  week_start: string;
  teaching_week: number;
  courses: CourseItem[];
}

/** 当前学期返回（对齐后端 CurrentSemesterDataDto） */
export interface CurrentSemesterResult {
  semester: SemesterRef;
  teaching_week_config: {
    current_week: number;
    total_weeks: number;
    start_date: string;
    end_date: string;
  };
}

/** 创建课程参数（后端未实现，保留契约字段） */
export interface CreateCourseParams {
  title: string;
  weekday: number;
  start_period: number;
  end_period: number;
  location: string;
  teacher: string;
  color?: string;
}

/** 导入日程参数（后端未实现，保留契约字段） */
export interface ImportScheduleParams {
  source: "excel" | "ical" | "json";
  content: string;
  overwrite?: boolean;
}

/** 导入日程返回（后端未实现，保留契约字段） */
export interface ImportScheduleResult {
  imported: number;
  skipped: number;
  failed: number;
}

/** 导入任务结果（后端未实现，保留契约字段） */
export interface ImportJobResult {
  job_id: string;
  status: "pending" | "processing" | "done" | "failed";
  imported: number;
  skipped: number;
  failed: number;
  message?: string;
}

/** 获取今日课表 */
export const getTodayScheduleApi = (): Promise<TodayScheduleResult> => {
  return request<TodayScheduleResult>({ url: "/schedule/today", method: "get" });
};

/** 获取周课表（week_start 为周一日期 YYYY-MM-DD，缺省取本周） */
export const getWeekScheduleApi = (params?: WeekScheduleParams): Promise<WeekScheduleResult> => {
  return request<WeekScheduleResult>({ url: "/schedule/week", method: "get", params });
};

/** 获取当前学期与教学周配置 */
export const getCurrentSemesterApi = (): Promise<CurrentSemesterResult> => {
  return request<CurrentSemesterResult>({ url: "/semesters/current", method: "get" });
};

/** 创建课程（后端未实现） */
export const createCourseApi = (data: CreateCourseParams): Promise<CourseItem> => {
  return request<CourseItem>({ url: "/schedule/courses", method: "post", data });
};

/** 导入日程（后端未实现） */
export const importScheduleApi = (data: ImportScheduleParams): Promise<ImportScheduleResult> => {
  return request<ImportScheduleResult>({ url: "/schedule/import", method: "post", data });
};

/** 删除课程（后端未实现） */
export const deleteCourseApi = (id: string): Promise<void> => {
  return request<void>({ url: `/schedule/courses/${id}`, method: "delete" });
};

/** 查询导入任务结果（后端未实现） */
export const getImportJobApi = (jobId: string): Promise<ImportJobResult> => {
  return request<ImportJobResult>({ url: `/schedule/import-jobs/${jobId}`, method: "get" });
};
