/**
 * 报修相关 API —— 对接 Rust 后端
 * 前端 /api/v1/repairs/* 经同源代理转发到后端 /api/v1/repairs/*
 */
import { request } from "@/utils/request.ts";

/** 报修分类 */
export interface RepairCategory {
  id: string;
  name: string;
  description?: string;
  icon?: string;
  sla_hours?: number;
}

/** 创建报修工单参数 */
export interface CreateRepairTicketParams {
  category_id: string;
  title: string;
  description: string;
  location: string;
  contact: string;
  priority?: "low" | "normal" | "high" | "urgent";
  attachments?: string[];
}

/** 报修工单 */
export interface RepairTicket {
  id: string;
  category_id: string;
  category_name?: string;
  title: string;
  description: string;
  location: string;
  contact: string;
  priority: "low" | "normal" | "high" | "urgent";
  status: "pending" | "assigned" | "processing" | "resolved" | "closed" | "rejected";
  created_at: string;
  updated_at: string;
  assigned_to?: string;
  attachments?: string[];
}

/** 我的报修工单查询参数 */
export interface MyRepairTicketsParams {
  status?: string;
  page?: number;
  page_size?: number;
}

/** 工单分页返回 */
export interface RepairTicketListResult {
  total: number;
  page: number;
  page_size: number;
  items: RepairTicket[];
}

/** 工单事件（状态流转记录） */
export interface RepairTicketEvent {
  id: string;
  ticket_id: string;
  event_type: string;
  from_status?: string;
  to_status?: string;
  operator: string;
  remark?: string;
  created_at: string;
}

/** 获取报修分类 */
export const getRepairCategoriesApi = (): Promise<RepairCategory[]> => {
  return request<RepairCategory[]>({ url: "/repairs/categories", method: "get" });
};

/** 创建报修工单 */
export const createRepairTicketApi = (data: CreateRepairTicketParams): Promise<RepairTicket> => {
  return request<RepairTicket>({ url: "/repairs/tickets", method: "post", data });
};

/** 获取我的报修工单列表 */
export const getMyRepairTicketsApi = (params: MyRepairTicketsParams): Promise<RepairTicketListResult> => {
  return request<RepairTicketListResult>({ url: "/repairs/tickets/mine", method: "get", params });
};

/** 获取报修工单详情 */
export const getRepairTicketDetailApi = (id: string): Promise<RepairTicket> => {
  return request<RepairTicket>({ url: `/repairs/tickets/${id}`, method: "get" });
};

/** 获取报修工单事件流 */
export const getRepairTicketEventsApi = (id: string): Promise<RepairTicketEvent[]> => {
  return request<RepairTicketEvent[]>({ url: `/repairs/tickets/${id}/events`, method: "get" });
};