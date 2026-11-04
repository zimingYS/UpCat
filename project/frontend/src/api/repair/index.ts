/**
 * 报修相关 API —— 对接 Rust 后端
 * 前端 /api/v1/repairs/* 经同源代理转发到后端
 */
import { request } from "@/utils/request.ts";

/** 报修分类 */
export interface RepairCategory {
  id: string;
  name: string;
  description?: string;
}

/** 工单状态枚举 */
export type RepairStatus =
  | "submitted"
  | "accepted"
  | "processing"
  | "pending_confirmation"
  | "completed"
  | "rejected"
  | "cancelled";

/** 报修工单（列表项 + 详情并集；列表仅返回 id/ticket_no/status/category_id/building/room/created_at） */
export interface RepairTicket {
  id: string;
  ticket_no: string;
  status: RepairStatus;
  category_id: string;
  building: string;
  room: string;
  created_at: string;
  // ---- 以下为详情端点返回 ----
  school_id?: string;
  campus_id?: string | null;
  creator_id?: string;
  location_detail?: string | null;
  description?: string;
  assignee_id?: string | null;
  updated_at?: string;
}

/** 工单流转事件（对齐后端 EventDto） */
export interface RepairEvent {
  id: string;
  operator_id: string;
  old_status: string | null;
  new_status: string;
  remark: string | null;
  created_at: string;
}

/** 创建报修请求参数 */
export interface CreateRepairParams {
  category_id: string;
  campus_id: string;
  building: string;
  room: string;
  location_detail: string;
  description: string;
  attachment_ids?: string[];
}

/** 报修列表响应（后端 PageDto：items/page/page_size/total） */
export interface RepairListResult {
  total: number;
  items: RepairTicket[];
  page?: number;
  page_size?: number;
}

/** 工单状态变更结果（accept/start/request-confirmation 等动作返回） */
export interface RepairStatusResult {
  id: string;
  ticket_no: string;
  status: RepairStatus;
}

export const repairApi = {
  /** 获取报修分类（后端 CategoryListDto：{ items }） */
  categories: () =>
    request<{ items: RepairCategory[] }>({ url: "/repair-categories", method: "get" }),

  /** 提交报修 */
  create: (data: CreateRepairParams) =>
    request<RepairTicket>({ url: "/repairs", method: "post", data }),

  /** 查询本人报修列表 */
  list: (params?: { status?: string; page?: number; page_size?: number }) =>
    request<RepairListResult>({ url: "/repairs", method: "get", params }),

  /** 工单详情 */
  detail: (id: string) =>
    request<RepairTicket>({ url: `/repairs/${id}`, method: "get" }),

  /** 工单流转历史（后端 EventsDto：{ items }） */
  events: (id: string) =>
    request<{ items: RepairEvent[] }>({ url: `/repairs/${id}/events`, method: "get" }),

  /** 取消工单 */
  cancel: (id: string, reason?: string) =>
    request({ url: `/repairs/${id}/cancel`, method: "post", data: reason ? { reason } : {} }),

  /** 确认维修完成 */
  confirmCompletion: (id: string) =>
    request({ url: `/repairs/${id}/confirm-completion`, method: "post" }),

  // ---- 管理端（服务管理员） ----

  /** 管理范围内工单列表 */
  adminList: (params?: {
    status?: string;
    school_id?: string;
    campus_id?: string;
    category_id?: string;
    created_from?: string;
    created_to?: string;
    page?: number;
    page_size?: number;
  }) =>
    request<RepairListResult>({ url: "/admin/repairs", method: "get", params }),

  /** 管理员查看工单详情 */
  adminDetail: (id: string) =>
    request<RepairTicket>({ url: `/admin/repairs/${id}`, method: "get" }),

  /** 受理工单 */
  accept: (id: string) =>
    request<RepairStatusResult>({ url: `/admin/repairs/${id}/accept`, method: "post" }),

  /** 开始处理 */
  start: (id: string) =>
    request<RepairStatusResult>({ url: `/admin/repairs/${id}/start`, method: "post" }),

  /** 标记维修完成并请求学生确认 */
  requestConfirmation: (id: string) =>
    request<RepairStatusResult>({ url: `/admin/repairs/${id}/request-confirmation`, method: "post" }),

  /** 退回工单（原因必填） */
  reject: (id: string, reason: string) =>
    request<RepairStatusResult>({ url: `/admin/repairs/${id}/reject`, method: "post", data: { reason } }),

  /** 重新打开工单（原因必填） */
  reopen: (id: string, reason: string) =>
    request<RepairStatusResult>({ url: `/admin/repairs/${id}/reopen`, method: "post", data: { reason } })
};