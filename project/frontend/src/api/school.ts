/**
 * 学校列表 API
 * 对接 Rust 后端 /api/v1/schools
 */
import { request } from "@/utils/request.ts";

export interface SchoolItem {
  id: string;
  name: string;
}

export const schoolApi = {
  list: () => request<{ items: SchoolItem[] }>({ url: "/schools", method: "get" }),
};