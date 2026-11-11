/**
 * 资讯文章管理 API —— 管理端增删改查 + 发布/下架
 * 对接 Rust 后端 /api/v1/admin/articles/*
 */
import { request } from "@/utils/request.ts";

export type ArticleStatus = "draft" | "published" | "offline";

export interface ArticleItem {
  id: string;
  title: string;
  summary: string;
  content: string;
  cover_url: string | null;
  status: ArticleStatus;
  /** 分类标签 slug（guide / abroad / postgrad / employ），未分类为 null */
  category: string | null;
  category_name: string | null;
  author_id: string;
  author_name: string;
  /** 阅读量（学生端打开详情 +1） */
  views_count: number;
  published_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface ArticleListResponse {
  items: ArticleItem[];
  total: number;
  page: number;
  page_size: number;
}

export interface ArticleStats {
  total: number;
  published: number;
  draft: number;
  offline: number;
  /** 全部文章累计阅读 */
  total_views: number;
}

export interface ArticleListQuery {
  keyword?: string;
  status?: string;
  category?: string;
  page?: number;
  page_size?: number;
}

export interface ArticlePayload {
  title: string;
  summary?: string;
  content: string;
  cover_url?: string | null;
  category?: string | null;
  /** 仅新建时生效：直接发布 */
  publish?: boolean;
}

export const articleApi = {
  list: (params: ArticleListQuery) =>
    request<ArticleListResponse>({ url: "/admin/articles", method: "get", params }),
  stats: () => request<ArticleStats>({ url: "/admin/articles/stats", method: "get" }),
  get: (id: string) => request<ArticleItem>({ url: `/admin/articles/${id}`, method: "get" }),
  create: (data: ArticlePayload) =>
    request<ArticleItem>({ url: "/admin/articles", method: "post", data }),
  update: (id: string, data: ArticlePayload) =>
    request<ArticleItem>({ url: `/admin/articles/${id}`, method: "put", data }),
  publish: (id: string) => request<void>({ url: `/admin/articles/${id}/publish`, method: "post" }),
  offline: (id: string) => request<void>({ url: `/admin/articles/${id}/offline`, method: "post" }),
  remove: (id: string) => request<void>({ url: `/admin/articles/${id}`, method: "delete" })
};
