/**
 * 提示词库 —— 管理端
 * 对接 Rust 后端 /api/v1/admin/prompts
 *
 * 系统提示词从「代码常量」变成可编辑资源：运营调措辞不必重建镜像。
 * 保存后 AI 服务 60 秒内生效（内网拉取带 TTL 缓存）。
 */
import { request } from "@/utils/request.ts";

export type PromptCategory = "base" | "intent" | "extra";

export interface PromptTemplate {
  id: string;
  /** 稳定标识：base / intent_campus / extra_xxx */
  slug: string;
  title: string;
  category: PromptCategory;
  content: string;
  enabled: boolean;
  sort_order: number;
  updated_by: string | null;
  created_at: string;
  updated_at: string;
  /** 正文字符数 */
  chars: number;
  /** 内置条目（base / intent_*），删除受限 */
  builtin: boolean;
}

export interface CreatePromptBody {
  slug?: string;
  title: string;
  category: PromptCategory;
  content: string;
  enabled?: boolean;
  sort_order?: number;
}

export interface UpdatePromptBody {
  title?: string;
  category?: PromptCategory;
  content?: string;
  enabled?: boolean;
  sort_order?: number;
}

export const promptApi = {
  list: () => request<PromptTemplate[]>({ url: "/admin/prompts", method: "get" }),
  create: (body: CreatePromptBody) =>
    request<PromptTemplate>({ url: "/admin/prompts", method: "post", data: body }),
  update: (id: string, body: UpdatePromptBody) =>
    request<PromptTemplate>({ url: `/admin/prompts/${id}`, method: "patch", data: body }),
  remove: (id: string) => request<void>({ url: `/admin/prompts/${id}`, method: "delete" })
};
