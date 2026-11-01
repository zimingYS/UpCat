/**
 * 工作台首页相关 API —— 对接 Rust 后端
 * 前端 /api/v1/home/* 经同源代理转发到后端 /api/v1/home/*
 */
import { request } from "@/utils/request.ts";

/** 工作台汇总数据 */
export interface HomeSummary {
  processing_count: number;
  todo_today_count: number;
  unread_notice_count: number;
  upcoming_events?: Array<{ id: string; title: string; start_at: string; location?: string }>;
  recent_applications?: Array<{
    id: string;
    name: string;
    status: string;
    status_type: "success" | "warning" | "danger" | "info";
    step?: string;
    updated_at: string;
  }>;
  quick_entries?: Array<{ key: string; title: string; dept: string; count: number }>;
}

/** 获取工作台汇总 */
export const getHomeSummaryApi = (): Promise<HomeSummary> => {
  return request<HomeSummary>({ url: "/home/summary", method: "get" });
};