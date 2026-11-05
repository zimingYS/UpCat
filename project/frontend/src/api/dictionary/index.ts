/**
 * 字典管理 API —— 对接 Rust 后端 /api/v1/dictionaries 与 /api/v1/admin/dictionaries
 */
import { request } from "@/utils/request.ts";

export interface DictCategoryDto {
  id: string;
  code: string;
  name: string;
  description: string | null;
  is_system: boolean;
  sort_order: number;
}

export interface DictItemDto {
  id: string;
  category_code: string;
  value: string;
  label: string;
  sort_order: number;
  is_enabled: boolean;
  extra: Record<string, unknown> | null;
}

export interface DictBundleDto {
  categories: { code: string; name: string; items: DictItemDto[] }[];
}

export interface CreateCategoryBody {
  code: string;
  name: string;
  description?: string | null;
  sort_order?: number;
}

export interface CreateItemBody {
  category_code: string;
  value: string;
  label: string;
  sort_order?: number;
  extra?: Record<string, unknown> | null;
}

export interface UpdateItemBody {
  label?: string;
  sort_order?: number;
  is_enabled?: boolean;
  extra?: Record<string, unknown> | null;
}

/** 列出全部字典（分类 + 条目） */
export const listDicts = (): Promise<DictBundleDto> =>
  request<DictBundleDto>({ url: "/dictionaries", method: "get" });

/** 管理视角：列出所有分类（含禁用项） */
export const adminListCategories = (): Promise<{ items: DictCategoryDto[] }> =>
  request<{ items: DictCategoryDto[] }>({ url: "/admin/dictionaries/categories", method: "get" });

/** 管理视角：列出指定分类的条目 */
export const adminListItems = (code: string): Promise<{ items: DictItemDto[] }> =>
  request<{ items: DictItemDto[] }>({ url: `/admin/dictionaries/categories/${code}/items`, method: "get" });

/** 创建分类 */
export const createCategory = (data: CreateCategoryBody): Promise<DictCategoryDto> =>
  request<DictCategoryDto>({ url: "/admin/dictionaries/categories", method: "post", data });

/** 创建条目 */
export const createItem = (data: CreateItemBody): Promise<DictItemDto> =>
  request<DictItemDto>({ url: "/admin/dictionaries/items", method: "post", data });

/** 更新条目 */
export const updateItem = (id: string, data: UpdateItemBody): Promise<DictItemDto> =>
  request<DictItemDto>({ url: `/admin/dictionaries/items/${id}`, method: "put", data });

/** 删除条目 */
export const deleteItem = (id: string): Promise<void> =>
  request<void>({ url: `/admin/dictionaries/items/${id}`, method: "delete" });