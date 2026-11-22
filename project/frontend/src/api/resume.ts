/**
 * 简历审核 API —— 对接 Rust 后端 `/api/v1/admin/resumes`、`/api/v1/teacher/resumes`
 *
 * 闭环：
 * - 学生提交简历 → 状态 pending → 教师/管理员审核（approved / needs_revision）
 * - 审核每次追加一条 resume_reviews（round 递增），历史可追溯
 * - 权限：管理员全站；教师可看可审核全部简历（application 层按角色收窄）
 */
import { request } from "@/utils/request.ts";

/** 简历状态 */
export type ResumeStatus = "draft" | "pending" | "approved" | "needs_revision";

/** 简历记录（列表 / 详情同构） */
export interface Resume {
  id: string;
  student_id: string;
  student_name: string;
  /** 学生头像相对路径，null = 未设置 */
  student_avatar_url: string | null;
  student_no: string | null;
  major: string | null;
  grade: string | null;
  /** 学生档案补充：班级 / GPA / 目标方向 / 技能标签 / 霍兰德代码 */
  class_name: string | null;
  gpa: number | null;
  goal_direction: string | null;
  skill_tags: string[];
  holland_code: string | null;
  title: string;
  status: ResumeStatus;
  is_primary: boolean;
  /** online / upload */
  source: string;
  template: string;
  version: number;
  /** 结构化正文：{"sections":[{"title":"教育经历","items":["…"]}]} */
  content: Record<string, unknown>;
  created_at: string;
  updated_at: string;
  /** 最近一次审核轮次；未审核为 null */
  review_round: number | null;
  review_verdict: string | null;
  review_comment: string | null;
  reviewer_name: string | null;
  reviewed_at: string | null;
}

export interface ResumeList {
  items: Resume[];
  total: number;
  page: number;
  page_size: number;
}

export interface ResumeStats {
  total: number;
  pending: number;
  approved: number;
  needs_revision: number;
  draft: number;
}

/** 审核记录条目 */
export interface ReviewEntry {
  round: number;
  verdict: string;
  comment: string;
  reviewer_name: string;
  created_at: string;
}

export interface ResumeListQuery {
  keyword?: string;
  status?: ResumeStatus | "";
  page?: number;
  page_size?: number;
}

/** 管理端 / 教师端共用 */
export type ResumeScope = "admin" | "teacher";

const base = (scope: ResumeScope) => (scope === "teacher" ? "/teacher/resumes" : "/admin/resumes");

export const resumeApi = {
  /** 列表（关键词 / 状态 / 分页，待审优先） */
  list: (scope: ResumeScope, params: ResumeListQuery = {}) =>
    request<ResumeList>({ url: base(scope), method: "get", params }),

  /** 看板统计 */
  stats: (scope: ResumeScope) =>
    request<ResumeStats>({ url: `${base(scope)}/stats`, method: "get" }),

  /** 详情（含结构化正文） */
  detail: (scope: ResumeScope, id: string) =>
    request<Resume>({ url: `${base(scope)}/${id}`, method: "get" }),

  /** 审核链（按轮次升序） */
  reviews: (scope: ResumeScope, id: string) =>
    request<ReviewEntry[]>({ url: `${base(scope)}/${id}/reviews`, method: "get" }),

  /** 审核：approved / needs_revision */
  review: (scope: ResumeScope, id: string, verdict: "approved" | "needs_revision", comment?: string) =>
    request<Resume>({ url: `${base(scope)}/${id}/review`, method: "post", data: { verdict, comment } }),

  /** 下载上传简历原件（blob）；未存档简历后端返 404 */
  download: (scope: ResumeScope, id: string) =>
    request<Blob>({ url: `${base(scope)}/${id}/download`, method: "get", responseType: "blob" })
};