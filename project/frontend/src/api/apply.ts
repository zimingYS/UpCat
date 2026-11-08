/**
 * 事务申请办理相关 API —— 对接 Rust 后端
 */
import { request } from "@/utils/request.ts";

/** 表单字段定义 */
export interface ApplyField {
  key: string;
  label: string;
  type: "input" | "textarea" | "date" | "daterange" | "select" | "upload" | "number";
  required?: boolean;
  placeholder?: string;
  options?: { value: string; label: string }[];
  max_length?: number;
  accept?: string;
  multiple?: boolean;
  default?: unknown;
}

/** 事项详情 */
export interface ApplyItem {
  id: string;
  title: string;
  icon: string;
  description: string;
  process: string[];
  materials: string[];
  notices: string[];
  fields: ApplyField[];
  estimate_days: number;
}

/** 提交申请参数 */
export interface SubmitApplyParams {
  item_id: string;
  form_data: Record<string, unknown>;
}

/** 提交申请返回 */
export interface SubmitApplyResult {
  apply_no: string;
  estimate_finish_time: string;
  track_url: string;
}

/** 申请进度节点 */
export interface ApplyTrackNode {
  id: string;
  title: string;
  description: string;
  status: "done" | "current" | "pending";
  time?: string;
}

/** 常见问题 */
export interface ApplyFaq {
  id: string;
  question: string;
  answer: string;
}

/** 获取事项详情 */
export const getApplyItemApi = (id: string): Promise<ApplyItem> => {
  return request<ApplyItem>({ url: `/applies/items/${id}`, method: "get" });
};

/** 提交申请 */
export const submitApplyApi = (data: SubmitApplyParams): Promise<SubmitApplyResult> => {
  return request<SubmitApplyResult>({ url: "/applies", method: "post", data });
};

/** 获取申请进度 */
export const getApplyTrackApi = (id: string): Promise<ApplyTrackNode[]> => {
  return request<ApplyTrackNode[]>({ url: `/applies/${id}/track`, method: "get" });
};

/** 获取常见问题 */
export const getApplyFaqApi = (itemId: string): Promise<ApplyFaq[]> => {
  return request<ApplyFaq[]>({ url: `/applies/items/${itemId}/faqs`, method: "get" });
};