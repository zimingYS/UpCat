/**
 * 通知公告相关 API —— 对接 Rust 后端
 */
import { request } from "@/utils/request.ts";

/** 公告项 */
export interface NoticeItem {
  id: string;
  title: string;
  publisher: string;
  publish_time: string;
  valid_from: string;
  valid_to: string;
  status: "active" | "expired" | "draft";
  is_read: boolean;
  content: string;
  read_count: number;
}

/** 公告列表参数 */
export interface NoticeListParams {
  page?: number;
  page_size?: number;
  keyword?: string;
  publisher?: string;
  status?: string;
}

/** 公告列表返回 */
export interface NoticeListResult {
  list: NoticeItem[];
  total: number;
}

/** 发布单位选项 */
export interface PublisherOption {
  value: string;
  label: string;
}

/** 获取公告列表 */
export const getNoticeListApi = (params: NoticeListParams): Promise<NoticeListResult> => {
  return request<NoticeListResult>({ url: "/notices", method: "get", params });
};

/** 获取公告详情 */
export const getNoticeDetailApi = (id: string): Promise<NoticeItem> => {
  return request<NoticeItem>({ url: `/notices/${id}`, method: "get" });
};

/** 标记公告已读 */
export const markNoticeReadApi = (id: string): Promise<void> => {
  return request<void>({ url: `/notices/${id}/read`, method: "post" });
};

/** 获取发布单位选项 */
export const getPublisherOptionsApi = (): Promise<PublisherOption[]> => {
  return request<PublisherOption[]>({ url: "/notices/publishers", method: "get" });
};