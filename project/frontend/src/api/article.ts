/**
 * 资讯文章 API —— 对接 Rust 后端 `/api/v1/admin/articles`、`/api/v1/teacher/articles`
 *
 * 闭环：
 * - 标签管理维护 `article_category` → 教师/管理员发文并绑定分类
 * - 学生端只看 published；教师端可看全部状态，但只能改自己创建的（author_id 收窄）
 * - 权限：管理员全站；教师可读全部 + 写自己的（application 层按角色收窄）
 */
import { request } from "@/utils/request.ts";

export type ArticleStatus = "draft" | "published" | "offline";

/** 文章记录（列表 / 详情同构） */
export interface Article {
  id: string;
  title: string;
  summary: string;
  content: string;
  cover_url: string | null;
  status: ArticleStatus;
  /** 分类标签 slug（如 guide），未分类为 null */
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

export interface ArticleList {
  items: Article[];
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
  status?: ArticleStatus | "";
  /** 分类 slug（article_category） */
  category?: string;
  page?: number;
  page_size?: number;
}

/** 新建 / 编辑文章入参 */
export interface ArticlePayload {
  title: string;
  summary?: string;
  content: string;
  cover_url?: string | null;
  /** 分类 slug；传空串表示取消分类 */
  category?: string;
  /** 仅新建时生效：直接发布 */
  publish?: boolean;
}

/** 管理端 / 教师端共用 */
export type ArticleScope = "admin" | "teacher";

const base = (scope: ArticleScope) => (scope === "teacher" ? "/teacher/articles" : "/admin/articles");

export const articleApi = {
  /** 列表（关键词 / 状态 / 分类 / 分页） */
  list: (scope: ArticleScope, params: ArticleListQuery = {}) =>
    request<ArticleList>({ url: base(scope), method: "get", params }),

  /** 看板统计 */
  stats: (scope: ArticleScope) =>
    request<ArticleStats>({ url: `${base(scope)}/stats`, method: "get" }),

  /** 详情 */
  detail: (scope: ArticleScope, id: string) =>
    request<Article>({ url: `${base(scope)}/${id}`, method: "get" }),

  /** 新建（默认草稿，可 publish=true 直接发布） */
  create: (scope: ArticleScope, data: ArticlePayload) =>
    request<Article>({ url: base(scope), method: "post", data }),

  /** 编辑 */
  update: (scope: ArticleScope, id: string, data: ArticlePayload) =>
    request<Article>({ url: `${base(scope)}/${id}`, method: "put", data }),

  /** 删除 */
  remove: (scope: ArticleScope, id: string) =>
    request<null>({ url: `${base(scope)}/${id}`, method: "delete" }),

  /** 发布 */
  publish: (scope: ArticleScope, id: string) =>
    request<null>({ url: `${base(scope)}/${id}/publish`, method: "post" }),

  /** 下架 */
  offline: (scope: ArticleScope, id: string) =>
    request<null>({ url: `${base(scope)}/${id}/offline`, method: "post" }),

  // ---- 学生端资讯中心（登录即可读，只出已发布） ----
  /** 已发布文章列表（分类 / 关键词 / 分页） */
  publishedList: (params: ArticleListQuery = {}) =>
    request<ArticleList>({ url: "/articles", method: "get", params }),

  /** 已发布文章详情（学生端资讯中心详情页；服务层强制只出 published） */
  publishedDetail: (id: string) =>
    request<Article>({ url: `/articles/${id}`, method: "get" }),

  /** 阅读计数 +1，返回累计阅读量 */
  recordRead: (id: string) =>
    request<number>({ url: `/articles/${id}/read`, method: "post" })
};