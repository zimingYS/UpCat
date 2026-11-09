/**
 * 毕业去向 API —— 对接 Rust 后端
 * - 学生：GET/PUT /me/destination
 * - 教师：GET /teacher/destinations、POST /teacher/destinations/{id}/review
 */
import { request } from "@/utils/request.ts";

/** 一条毕业去向记录 */
export interface CareerOutcome {
  id: string;
  kind: "further_study" | "employment" | "job_hunting";
  institution_id: string | null;
  institution_name: string | null;
  company: string | null;
  position: string | null;
  /** pending 待确认 / confirmed 已确认 / rejected 已退回 */
  status: "pending" | "confirmed" | "rejected";
  reject_reason: string | null;
  confirmed_at: string | null;
  updated_at: string;
}

/** 学生去向页数据 */
export interface MyDestination {
  outcome: CareerOutcome | null;
  stats: { targets: number; locked: number; pending: number };
}

/** 学生登记/更新去向 */
export const getMyDestinationApi = (): Promise<MyDestination> => {
  return request({ url: "/me/destination", method: "get" });
};

export const upsertDestinationApi = (data: {
  kind: string;
  institution_id?: string;
  company?: string;
  position?: string;
}): Promise<CareerOutcome> => {
  return request({ url: "/me/destination", method: "put", data });
};

/** 教师端：去向列表（含学生姓名/学号）+ 分布汇总 */
export interface DestinationTeacherItem extends CareerOutcome {
  student_id: string;
  student_name: string | null;
  student_no: string | null;
}

export interface TeacherDestinationList {
  items: DestinationTeacherItem[];
  summary: { further_study: number; employment: number; job_hunting: number; pending: number };
}

export const getTeacherDestinationsApi = (): Promise<TeacherDestinationList> => {
  return request({ url: "/teacher/destinations", method: "get" });
};

/** 教师端：确认或退回 */
export const reviewDestinationApi = (
  studentId: string,
  action: "confirm" | "reject",
  reason?: string
): Promise<CareerOutcome> => {
  return request({
    url: `/teacher/destinations/${studentId}/review`,
    method: "post",
    data: { action, reason }
  });
};
