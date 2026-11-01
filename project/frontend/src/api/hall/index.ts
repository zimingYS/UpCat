/**
 * 办事大厅 API —— 可办事项浏览
 * 对接 Rust 后端 /api/v1/hall/*（dev 环境由 mock 拦截，生产走同源代理）
 */
import { request } from "@/utils/request.ts";

/** 事项分类 */
export interface HallCategory {
  key: string;
  label: string;
}

/** 可办事项 */
export interface HallItem {
  id: string;
  title: string;
  description: string;
  category: string;
  icon: string;
  handler_count: number;
}

/** 获取事项分类列表 */
export const getHallCategoriesApi = (): Promise<HallCategory[]> => {
  return request<HallCategory[]>({ url: "/hall/categories", method: "get" });
};

/** 获取可办事项列表（可按分类与关键字过滤） */
export const getHallItemsApi = (params?: { category?: string; keyword?: string }): Promise<HallItem[]> => {
  return request<HallItem[]>({ url: "/hall/items", method: "get", params });
};