/**
 * 我的申请 API —— 申请记录与详情
 * 对接 Rust 后端 /api/v1/applications/*
 */
import { request } from "@/utils/request.ts";
import { APPLICATION_STATUS_DICT } from "@/dict/application-status.ts";
import type { ApplicationStatus } from "@/dict/application-status.ts";

/** 申请状态枚举（统一从字典导出，单一事实源） */
export type { ApplicationStatus };

/** 申请记录 */
export interface ApplicationItem {
  id: string;
  type: string;
  title: string;
  status: ApplicationStatus;
  submitted_at: string;
}

/** 处理历史时间线节点 */
export interface ProcessNode {
  id: string;
  action: string;
  operator: string;
  time: string;
  remark: string;
}

/** 申请详情 */
export interface ApplicationDetail {
  id: string;
  type: string;
  title: string;
  status: ApplicationStatus;
  submitted_at: string;
  content: string;
  history: ProcessNode[];
}

/** 分页结果 */
export interface PageResult<T> {
  list: T[];
  total: number;
}

/** 状态中文映射（从字典派生，保持向后兼容） */
export const statusLabel: Record<ApplicationStatus, string> = Object.fromEntries(
  (Object.keys(APPLICATION_STATUS_DICT) as ApplicationStatus[]).map(
    (k) => [k, APPLICATION_STATUS_DICT[k].label],
  ),
) as Record<ApplicationStatus, string>;

/** 获取我的申请列表（支持状态筛选与分页） */
export const getMyApplicationsApi = (params: {
  status?: ApplicationStatus | "all";
  page: number;
  page_size: number;
}): Promise<PageResult<ApplicationItem>> => {
  return request<PageResult<ApplicationItem>>({ url: "/applications", method: "get", params });
};

/** 获取申请详情（含处理历史时间线） */
export const getApplicationDetailApi = (id: string): Promise<ApplicationDetail> => {
  return request<ApplicationDetail>({ url: `/applications/${id}`, method: "get" });
};