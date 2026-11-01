/**
 * 通知公告相关 API —— 对接 Rust 后端
 * 前端 /api/v1/announcements/* 经同源代理转发到后端 /api/v1/announcements/*
 */
import { request } from "@/utils/request.ts";

/** 公告 */
export interface Announcement {
  id: string;
  title: string;
  dept: string;
  category?: string;
  summary?: string;
  priority?: "low" | "normal" | "high" | "urgent";
  is_read?: boolean;
  published_at: string;
  view_count: number;
  cover_url?: string;
}

/** 公告列表查询参数 */
export interface AnnouncementsParams {
  category?: string;
  keyword?: string;
  is_read?: boolean;
  page?: number;
  page_size?: number;
}

/** 公告列表返回 */
export interface AnnouncementListResult {
  total: number;
  page: number;
  page_size: number;
  items: Announcement[];
}

/** 公告详情 */
export interface AnnouncementDetail extends Announcement {
  content: string;
  attachments?: Array<{ name: string; url: string; size: number }>;
  related?: Announcement[];
}

/** 标记已读返回 */
export interface MarkReadResult {
  id: string;
  is_read: boolean;
  read_at: string;
}

/** 获取公告列表 */
export const getAnnouncementsApi = (params: AnnouncementsParams): Promise<AnnouncementListResult> => {
  return request<AnnouncementListResult>({ url: "/announcements", method: "get", params });
};

/** 获取公告详情 */
export const getAnnouncementDetailApi = (id: string): Promise<AnnouncementDetail> => {
  return request<AnnouncementDetail>({ url: `/announcements/${id}`, method: "get" });
};

/** 标记公告已读 */
export const markAnnouncementReadApi = (id: string): Promise<MarkReadResult> => {
  return request<MarkReadResult>({ url: `/announcements/${id}/read`, method: "post" });
};