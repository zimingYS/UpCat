/**
 * 个人通知相关 API —— 对接 Rust 后端
 * 区别于 notice.ts（全校公告 /notices），本模块对应 /notifications 个人通知
 */
import { request } from "@/utils/request.ts";

/** 通知分类：`system` 系统公告，`resume` 简历审核，`job` 职位上架 */
export type NotificationType =
  | "repair"
  | "workflow"
  | "announcement"
  | "schedule"
  | "system"
  | "resume"
  | "job";

/** 通知项 */
export interface NotificationItem {
  id: string;
  type: NotificationType;
  title: string;
  content: string;
  is_read: boolean;
  created_at: string;
  link?: string;
}

/** 通知列表参数 */
export interface NotificationListParams {
  page?: number;
  page_size?: number;
  type?: NotificationType;
  is_read?: boolean;
}

/** 通知列表返回 */
export interface NotificationListResult {
  list: NotificationItem[];
  total: number;
  unread_count: number;
}

/** 获取个人通知列表 */
export const getNotificationListApi = (params: NotificationListParams): Promise<NotificationListResult> => {
  return request<NotificationListResult>({ url: "/notifications", method: "get", params });
};

/** 标记单条通知已读 */
export const markNotificationReadApi = (id: string): Promise<void> => {
  return request<void>({ url: `/notifications/${id}/read`, method: "post" });
};

/** 未读数（WS 重连对账用，不拉整页列表） */
export const getUnreadCountApi = (): Promise<{ count: number }> => {
  return request<{ count: number }>({ url: "/notifications/unread-count", method: "get" });
};

/** WebSocket 一次性连接票据（60 秒内有效、仅能用一次） */
export interface WsTicket {
  ticket: string;
  expires_in: number;
}

export const createWsTicketApi = (): Promise<WsTicket> => {
  return request<WsTicket>({ url: "/ws/ticket", method: "post" });
};