/**
 * 升学规划 API —— 对接 Rust 后端 /api/v1/plan/*
 * 目标（study_targets）/ AI 规划（study_plans）/ 备考打卡（plan_checkins）
 */
import { request } from "@/utils/request.ts";

/** 升学/求职目标 */
export interface StudyTarget {
  id: string;
  kind: "kaoyan" | "baoyan" | "liuxue" | "job";
  institution_id: string | null;
  institution_name: string | null;
  major_id: string | null;
  major_name: string | null;
  status: "considering" | "preparing" | "submitted" | "abandoned";
  note: string | null;
  /** 该目标是否已登记录取结果 */
  locked: boolean;
  created_at: string;
}

/** 规划阶段 */
export interface PlanPhase {
  title: string;
  weeks?: string;
  focus?: string;
  tasks: string[];
}

/** 当前规划 */
export interface StudyPlan {
  id: string;
  version: number;
  title: string;
  phases: PlanPhase[];
  advice: string[];
  generated_by: "ai" | "manual";
  created_at: string;
}

/** 备考打卡 */
export interface PlanCheckin {
  id: string;
  log_date: string;
  task_key: string;
  minutes: number;
  mock_score: number | null;
  note: string | null;
}

/** 目标列表 */
export const getPlanTargetsApi = (): Promise<{ items: StudyTarget[]; locked_count: number }> => {
  return request({ url: "/plan/targets", method: "get" });
};

/** 新增目标 */
export const createPlanTargetApi = (data: {
  kind: string;
  institution_id?: string;
  major_id?: string;
  note?: string;
}): Promise<StudyTarget> => {
  return request({ url: "/plan/targets", method: "post", data });
};

/** 更新目标（状态/备注） */
export const updatePlanTargetApi = (
  id: string,
  data: { status?: string; note?: string }
): Promise<StudyTarget> => {
  return request({ url: `/plan/targets/${id}`, method: "patch", data });
};

/** 删除目标 */
export const deletePlanTargetApi = (id: string): Promise<void> => {
  return request({ url: `/plan/targets/${id}`, method: "delete" });
};

/** 当前规划 + 最近打卡 */
export const getCurrentPlanApi = (
  days = 30
): Promise<{ plan: StudyPlan | null; checkins: PlanCheckin[]; checkin_days: string[] }> => {
  return request({ url: "/plan/current", method: "get", params: { days } });
};

/** AI 生成规划（可选聚焦某个目标） */
export const generatePlanApi = (targetId?: string): Promise<StudyPlan> => {
  return request({ url: "/plan/generate", method: "post", data: { target_id: targetId } });
};

/** 备考打卡（upsert：同日同任务覆盖） */
export const upsertCheckinApi = (data: {
  log_date: string;
  task_key: string;
  minutes?: number;
  mock_score?: number;
  note?: string;
}): Promise<PlanCheckin> => {
  return request({ url: "/plan/checkins", method: "post", data });
};

/** 打卡记录 */
export const getPlanCheckinsApi = (days = 30): Promise<PlanCheckin[]> => {
  return request({ url: "/plan/checkins", method: "get", params: { days } });
};
