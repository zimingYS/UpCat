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

/** 报修工单 */
export interface RepairTicket {
  id: string;
  ticket_no: string;
  category_id: string;
  category_name: string;
  campus_id: string;
  building: string;
  room: string;
  location_detail: string;
  description: string;
  status: RepairStatus;
  created_at: string;
  updated_at: string;
}

/** 工单流转事件 */
export interface RepairEvent {
  id: string;
  ticket_id: string;
  action: string;
  from_status: string;
  to_status: string;
  operator: string;
  remark: string;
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

/** 报修列表响应 */
export interface RepairListResult {
  total: number;
  items: RepairTicket[];
}

export const repairApi = {
  /** 获取报修分类 */
  categories: () =>
    request<RepairCategory[]>({ url: "/repair-categories", method: "get" }),

  /** 提交报修 */
  create: (data: CreateRepairParams) =>
    request<RepairTicket>({ url: "/repairs", method: "post", data }),

  /** 查询本人报修列表 */
  list: (params?: { status?: string; page?: number; page_size?: number }) =>
    request<RepairListResult>({ url: "/repairs", method: "get", params }),

  /** 工单详情 */
  detail: (id: string) =>
    request<RepairTicket>({ url: `/repairs/${id}`, method: "get" }),

  /** 工单流转历史 */
  events: (id: string) =>
    request<RepairEvent[]>({ url: `/repairs/${id}/events`, method: "get" }),

  /** 取消工单 */
  cancel: (id: string) =>
    request({ url: `/repairs/${id}/cancel`, method: "post" }),

  /** 确认维修完成 */
  confirmCompletion: (id: string) =>
    request({ url: `/repairs/${id}/confirm-completion`, method: "post" })
};