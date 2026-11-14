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
  /** 绑定的升学目标 id（生成时指定；手动/兜底规划为 null） */
  target_id: string | null;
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

/**
 * 学生水平基准：冲/稳/保分层的比较尺。
 *
 * 位次优先级：手填位次 > 按分数插值；分数优先级：手填分数 > 最近一次模考打卡。
 * 两者都为空时 `rank_source === "none"`，界面回退到院校库三分位粗分。
 */
export interface PlanBaseline {
  rank: number | null;
  rank_source: "manual" | "estimated" | "none";
  score: number | null;
  score_source: "manual" | "mock" | "none";
  score_date: string | null;
  sample_size: number;
}

/** 读取基准 */
export const getPlanBaselineApi = (): Promise<PlanBaseline> => {
  return request({ url: "/plan/baseline", method: "get" });
};

/** 更新基准（两个字段都可空，皆空表示清除） */
export const updatePlanBaselineApi = (data: {
  score?: number;
  rank?: number;
}): Promise<PlanBaseline> => {
  return request({ url: "/plan/baseline", method: "put", data });
};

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

/** AI 生成规划（可选聚焦某个目标；生成耗时 30-90s，超时与中断单独控制） */
export const generatePlanApi = (targetId?: string, signal?: AbortSignal): Promise<StudyPlan> => {
  return request({
    url: "/plan/generate",
    method: "post",
    data: { target_id: targetId },
    timeout: 150000,
    signal
  });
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
