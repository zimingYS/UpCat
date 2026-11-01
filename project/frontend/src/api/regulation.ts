/**
 * 制度文件库相关 API —— 对接 Rust 后端
 */
import { request } from "@/utils/request.ts";

/** 制度文档项 */
export interface RegulationDoc {
  id: string;
  title: string;
  publisher: string;
  doc_no: string;
  version: string;
  effective_date: string;
  status: "effective" | "repealed" | "draft";
  category: string;
  content: string;
  clauses: RegulationClause[];
}

/** 相关条款 */
export interface RegulationClause {
  id: string;
  clause_no: string;
  title: string;
  content: string;
}

/** 文档列表参数 */
export interface RegulationListParams {
  page?: number;
  page_size?: number;
  keyword?: string;
  category?: string;
}

/** 文档列表返回 */
export interface RegulationListResult {
  list: RegulationDoc[];
  total: number;
}

/** 分类选项 */
export interface CategoryOption {
  value: string;
  label: string;
}

/** 获取制度文档列表 */
export const getRegulationListApi = (params: RegulationListParams): Promise<RegulationListResult> => {
  return request<RegulationListResult>({ url: "/regulations", method: "get", params });
};

/** 获取制度文档详情 */
export const getRegulationDetailApi = (id: string): Promise<RegulationDoc> => {
  return request<RegulationDoc>({ url: `/regulations/${id}`, method: "get" });
};

/** 获取分类选项 */
export const getCategoryOptionsApi = (): Promise<CategoryOption[]> => {
  return request<CategoryOption[]>({ url: "/regulations/categories", method: "get" });
};