/**
 * 工作流/办事流程相关 API —— 对接 Rust 后端
 * 前端 /api/v1/workflows/* 与 /api/v1/checklists/* 经同源代理转发
 */
import { request } from "@/utils/request.ts";

/** 工作流定义 */
export interface Workflow {
  id: string;
  code: string;
  name: string;
  description?: string;
  dept?: string;
  category?: string;
  steps: WorkflowStep[];
  sla_hours?: number;
  status: "active" | "disabled";
  created_at: string;
  updated_at: string;
}

/** 工作流步骤 */
export interface WorkflowStep {
  index: number;
  name: string;
  approver_role?: string;
  description?: string;
  fields?: unknown[];
}

/** 工作流列表查询参数 */
export interface WorkflowsParams {
  keyword?: string;
  category?: string;
  dept?: string;
  page?: number;
  page_size?: number;
}

/** 工作流列表返回 */
export interface WorkflowListResult {
  total: number;
  page: number;
  page_size: number;
  items: Workflow[];
}

/** 我的待办清单 */
export interface Checklist {
  id: string;
  title: string;
  workflow_id?: string;
  workflow_name?: string;
  status: "pending" | "in_progress" | "completed" | "rejected" | "cancelled";
  due_at?: string;
  priority: "low" | "normal" | "high" | "urgent";
  items: ChecklistItem[];
  created_at: string;
  updated_at: string;
}

/** 清单项 */
export interface ChecklistItem {
  id: string;
  checklist_id: string;
  label: string;
  value?: unknown;
  type: "text" | "file" | "select" | "date" | "boolean";
  required: boolean;
  done: boolean;
  remark?: string;
}

/** 创建清单参数 */
export interface CreateChecklistParams {
  workflow_id: string;
  title?: string;
  initial_values?: Record<string, unknown>;
}

/** 更新清单项参数 */
export interface UpdateChecklistItemParams {
  value?: unknown;
  done?: boolean;
  remark?: string;
}

/** 获取工作流列表 */
export const getWorkflowsApi = (params: WorkflowsParams): Promise<WorkflowListResult> => {
  return request<WorkflowListResult>({ url: "/workflows", method: "get", params });
};

/** 获取工作流详情 */
export const getWorkflowDetailApi = (id: string): Promise<Workflow> => {
  return request<Workflow>({ url: `/workflows/${id}`, method: "get" });
};

/** 获取我的待办清单 */
export const getMyChecklistsApi = (): Promise<Checklist[]> => {
  return request<Checklist[]>({ url: "/checklists/mine", method: "get" });
};

/** 创建清单 */
export const createChecklistApi = (data: CreateChecklistParams): Promise<Checklist> => {
  return request<Checklist>({ url: "/checklists", method: "post", data });
};

/** 更新清单项 */
export const updateChecklistItemApi = (id: string, data: UpdateChecklistItemParams): Promise<ChecklistItem> => {
  return request<ChecklistItem>({ url: `/checklist-items/${id}`, method: "patch", data });
};