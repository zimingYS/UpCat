/**
 * AI 分析报告 API —— 管理端 / 教师端共用
 * 对接 Rust 后端 `/api/v1/admin/reports/*`、`/api/v1/teacher/reports/*`
 *
 * 权限口径由后端保证：admin 全量；教师只能看 / 删自己生成的报告，
 * 生成时聚合范围自动收窄到本人指导的学生。
 * 生成接口同步返回：rule 引擎（聚合 + 确定性模板）或 llm 引擎（模型组织语言，
 * 未配置密钥时后端自动降级 rule 并在正文注明）。两种引擎共用同一份聚合指标。
 */
import { request } from "@/utils/request.ts";

export type ReportStatus = "pending" | "running" | "done" | "failed";
export type ReportKind = "employment" | "ability" | "market";
export type ReportScope = "platform" | "grade" | "class" | "major";
/** rule = 确定性聚合模板；llm = 模型组织语言（不可用时后端自动降级 rule） */
export type ReportEngine = "rule" | "llm";

/** 管理端 / 教师端共用 */
export type ReportApiScope = "admin" | "teacher";

export interface ReportMetrics {
  overview?: {
    users?: { total?: number; students?: number; teachers?: number; admins?: number; active?: number };
    jobs?: { total?: number; published?: number; draft?: number; closed?: number };
    knowledge?: { documents?: number; chunks?: number; pending_review?: number; embedded_chunks?: number };
    applications?: { total?: number; submitted?: number; screening?: number; interview?: number; offer?: number };
    job_categories?: { name: string; count: number }[];
  };
  resumes?: { total?: number; pending?: number; approved?: number; needs_revision?: number; draft?: number };
  /** 口径内学生群像：详情页统计行与左列表「覆盖 N 人」的唯一数据源 */
  cohort?: {
    students?: number;
    destinations?: number;
    employment?: number;
    further_study?: number;
    applications?: number;
    offers?: number;
  };
}

export interface ReportItem {
  id: string;
  title: string;
  kind: ReportKind;
  scope: ReportScope;
  scope_value: string | null;
  status: ReportStatus;
  /** rule（聚合模板）/ llm（大模型） */
  engine: string;
  summary: string;
  /** Markdown 正文 */
  content: string;
  metrics: ReportMetrics;
  error: string | null;
  /** 生成者（教师端鉴权由后端保证，此处仅展示） */
  generated_by: string | null;
  generated_by_name: string | null;
  created_at: string;
  finished_at: string | null;
}

export interface ReportListResponse {
  items: ReportItem[];
  total: number;
  page: number;
  page_size: number;
}

export interface ReportStats {
  total: number;
  done: number;
  running: number;
  failed: number;
}

export interface ReportListQuery {
  keyword?: string;
  status?: string;
  kind?: string;
  page?: number;
  page_size?: number;
}

export interface GenerateReportPayload {
  title: string;
  kind?: ReportKind;
  scope?: ReportScope;
  scope_value?: string;
  /** 省略时后端默认使用 rule 引擎 */
  engine?: ReportEngine;
}

/** 统计范围可选项（年级 / 班级 / 专业 / 指导老师），由后端从真实台账聚合。 */
export interface ScopeOption {
  value: string;
  label: string;
  students: number;
}

export interface ScopeOptions {
  /** 口径内学生总数（不筛选时的基数） */
  total_students: number;
  grades: ScopeOption[];
  classes: ScopeOption[];
  majors: ScopeOption[];
  /** 仅管理端返回 */
  advisors: ScopeOption[];
}

const base = (scope: ReportApiScope) => (scope === "teacher" ? "/teacher/reports" : "/admin/reports");

export const reportApi = {
  list: (scope: ReportApiScope, params: ReportListQuery) =>
    request<ReportListResponse>({ url: base(scope), method: "get", params }),
  stats: (scope: ReportApiScope) =>
    request<ReportStats>({ url: `${base(scope)}/stats`, method: "get" }),
  /** 生成对话框的统计范围下拉：年级 / 班级 / 专业（+ 管理端教师列表） */
  scopeOptions: (scope: ReportApiScope) =>
    request<ScopeOptions>({ url: `${base(scope)}/scope-options`, method: "get" }),
  get: (scope: ReportApiScope, id: string) =>
    request<ReportItem>({ url: `${base(scope)}/${id}`, method: "get" }),
  generate: (scope: ReportApiScope, data: GenerateReportPayload) =>
    request<ReportItem>({ url: `${base(scope)}/generate`, method: "post", data }),
  remove: (scope: ReportApiScope, id: string) =>
    request<void>({ url: `${base(scope)}/${id}`, method: "delete" })
};
