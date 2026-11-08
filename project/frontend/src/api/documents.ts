/**
 * 制度文件库相关 API —— 对接 Rust 后端
 * 前端 /api/v1/documents/* 经同源代理转发到后端 /api/v1/documents/*
 */
import { request } from "@/utils/request.ts";

/** 文档分类 */
export interface DocumentCategory {
  id: string;
  name: string;
  parent_id?: string;
}

/** 制度文档 */
export interface DocumentItem {
  id: string;
  title: string;
  category_id?: string;
  category_name?: string;
  dept: string;
  summary?: string;
  file_url?: string;
  file_size?: number;
  file_type?: string;
  effective_at?: string;
  status: "draft" | "published" | "archived";
  view_count: number;
  created_at: string;
  updated_at: string;
  tags?: string[];
}

/** 文档列表查询参数 */
export interface DocumentsParams {
  category_id?: string;
  keyword?: string;
  status?: string;
  page?: number;
  page_size?: number;
}

/** 文档列表返回 */
export interface DocumentListResult {
  total: number;
  page: number;
  page_size: number;
  items: DocumentItem[];
}

/** 文档详情 */
export interface DocumentDetail extends DocumentItem {
  content?: string;
  attachments?: Array<{ name: string; url: string; size: number }>;
  related?: DocumentItem[];
}

/** 文档搜索参数 */
export interface SearchDocumentsParams {
  query: string;
  category_id?: string;
  limit?: number;
  offset?: number;
  filters?: Record<string, unknown>;
}

/** 文档搜索结果项 */
export interface SearchDocumentHit {
  id: string;
  title: string;
  summary?: string;
  score: number;
  highlight?: string;
  category_name?: string;
  dept?: string;
}

/** 文档搜索返回 */
export interface SearchDocumentsResult {
  total: number;
  took_ms: number;
  hits: SearchDocumentHit[];
}

/** 获取文档列表 */
export const getDocumentsApi = (params: DocumentsParams): Promise<DocumentListResult> => {
  return request<DocumentListResult>({ url: "/documents", method: "get", params });
};

/** 获取文档详情 */
export const getDocumentDetailApi = (id: string): Promise<DocumentDetail> => {
  return request<DocumentDetail>({ url: `/documents/${id}`, method: "get" });
};

/** 搜索文档 */
export const searchDocumentsApi = (data: SearchDocumentsParams): Promise<SearchDocumentsResult> => {
  return request<SearchDocumentsResult>({ url: "/documents/search", method: "post", data });
};