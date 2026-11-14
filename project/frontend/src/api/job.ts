/**
 * 招聘职位 API —— 对接 Rust 后端 `/api/v1/jobs`、`/api/v1/admin/jobs`、`/api/v1/teacher/jobs`
 *
 * 闭环：
 * - 标签管理维护 `job_category` → 管理员或教师发布职位并绑定标签（`job_tags`）
 * - 学生端职位广场按同一份标签字典筛选，详情读同一条记录
 * - 权限：管理员管全站；教师只管理本人发布的职位（后端按 `publisher_id` 收窄）
 */
import { request } from "@/utils/request.ts";

/** 公司头像上传结果 */
export interface CompanyLogoResult {
  logo_url: string;
}

/** 职位标签（来自 tags.kind = 'job_category'） */
export interface JobTag {
  id: string;
  name: string;
  slug: string;
  color: string;
}

export type JobStatus = "draft" | "published" | "closed";

/** 职位（列表与详情同构） */
export interface Job {
  id: string;
  title: string;
  company: string;
  /** 公司头像地址（同公司职位共享；null 时前端回退品牌图/首字占位） */
  company_logo: string | null;
  employment_type: string | null;
  location: string | null;
  salary_min: number | null;
  salary_max: number | null;
  /** 后端拼好的薪资文案，如 20-40K */
  salary_text: string;
  degree_required: string | null;
  skills: string[];
  description: string;
  status: JobStatus;
  published_at: string | null;
  deadline: string | null;
  created_at: string;
  publisher_id: string;
  /** 发布人账号名（管理端/教师端区分是否本人发布） */
  publisher_name: string | null;
  tags: JobTag[];
  /** 详情页浏览计数 */
  view_count: number;
  /** 有效投递数（不含已撤回） */
  application_count: number;
}

export interface JobListQuery {
  keyword?: string;
  /** 标签 slug，如 backend */
  tag?: string;
  /** 仅管理端/教师端生效 */
  status?: JobStatus | "";
  sort?: "newest" | "salary" | "hot";
  /** 工作城市精确匹配（左侧筛选） */
  city?: string;
  /** 职位类型精确匹配：全职 / 实习…（左侧筛选） */
  employment_type?: string;
  /** 月薪档：0-8 / 8-15 / 15-25 / 25-（左侧筛选） */
  salary_band?: string;
  /** 教师端：true 只看本人发布的职位；缺省为「本人全部 + 全站已发布」 */
  mine?: boolean;
  page?: number;
  page_size?: number;
}

/** 单个筛选项及计数 */
export interface JobFacetItem {
  name: string;
  key: string;
  count: number;
}

/** 学生端左侧筛选分面（全部已发布职位口径） */
export interface JobFacets {
  total: number;
  categories: JobFacetItem[];
  cities: JobFacetItem[];
  salary_bands: JobFacetItem[];
  employment_types: JobFacetItem[];
}

export interface JobList {
  items: Job[];
  total: number;
  page: number;
  page_size: number;
}

export interface JobStats {
  total: number;
  published: number;
  draft: number;
  closed: number;
  /** 已发布但截止日期已过（「已截止」） */
  expired: number;
  /** 有效投递总数（不含已撤回） */
  total_applications: number;
  /** 浏览总数 */
  total_views: number;
}

/** 新建 / 编辑职位入参 */
export interface JobPayload {
  title: string;
  company: string;
  /** 公司头像地址；传 null 表示恢复默认（同公司职位一并清除） */
  company_logo?: string | null;
  employment_type?: string | null;
  location?: string | null;
  salary_min?: number | null;
  salary_max?: number | null;
  degree_required?: string | null;
  skills: string[];
  description: string;
  /** YYYY-MM-DD */
  deadline?: string | null;
  tag_ids: string[];
  /** 仅新建生效：draft（默认）/ published */
  status?: JobStatus;
}

/** 管理端 / 教师端共用的职位管理范围 */
export type JobScope = "admin" | "teacher";

/** 管理接口前缀：管理员全站，教师本人 */
const manageBase = (scope: JobScope) => (scope === "teacher" ? "/teacher/jobs" : "/admin/jobs");

/** 投递流转汇总（教师端看板 / 管理端投递处理共用） */
export interface FlowSummary {
  submitted: number;
  screening: number;
  interview: number;
  offer: number;
  accepted: number;
  rejected: number;
}

/** 面试安排（教师端看板统计用） */
export interface FlowInterview {
  id: string;
  application_id: string;
  job_title: string;
  company: string;
  student_name: string;
  round: number;
  scheduled_at: string | null;
  mode: string | null;
  location: string | null;
  meeting_url: string | null;
  status: string;
  /** 学生提交的改期 / 无法参加原因（null = 无待处理申请） */
  reschedule_note: string | null;
  reschedule_requested_at: string | null;
}

/** Offer 记录（教师端看板统计用） */
export interface FlowOffer {
  id: string;
  application_id: string;
  job_title: string;
  company: string;
  student_name: string;
  position: string | null;
  salary: string | null;
  status: string;
  expires_at: string | null;
  responded_at: string | null;
  created_at: string;
}

export const jobApi = {
  /** 投递流转汇总（教师与管理员可读） */
  flowSummary: () => request<FlowSummary>({ url: "/admin/applications/summary", method: "get" }),
  /** 最近面试安排（教师与管理员可读） */
  flowInterviews: (limit = 200) =>
    request<FlowInterview[]>({ url: "/admin/interviews", method: "get", params: { limit } }),
  /** 最近 Offer（教师与管理员可读） */
  flowOffers: (limit = 200) =>
    request<FlowOffer[]>({ url: "/admin/offers", method: "get", params: { limit } }),
  /** 学生端职位广场：只返回已发布职位 */
  list: (params: JobListQuery = {}) => request<JobList>({ url: "/jobs", method: "get", params }),

  /** 学生端左侧筛选分面：类目 / 城市 / 月薪档 / 职位类型计数 */
  facets: () => request<JobFacets>({ url: "/jobs/facets", method: "get" }),

  /** 职位详情 */
  detail: (id: string) => request<Job>({ url: `/jobs/${id}`, method: "get" }),

  /** 管理列表（管理员全站 / 教师本人，含草稿与已下架） */
  managedList: (scope: JobScope, params: JobListQuery = {}) =>
    request<JobList>({ url: manageBase(scope), method: "get", params }),

  /** 管理看板统计（随 scope 收窄；教师传 mine=true 只看本人） */
  managedStats: (scope: JobScope, mine = false) =>
    request<JobStats>({ url: `${manageBase(scope)}/stats`, method: "get", params: { mine } }),

  /** 新建职位 */
  create: (scope: JobScope, data: JobPayload) =>
    request<string>({ url: manageBase(scope), method: "post", data }),

  /** 编辑职位（标签覆盖式重绑） */
  update: (scope: JobScope, id: string, data: JobPayload) =>
    request<null>({ url: `${manageBase(scope)}/${id}`, method: "put", data }),

  /** 删除职位 */
  remove: (scope: JobScope, id: string) =>
    request<null>({ url: `${manageBase(scope)}/${id}`, method: "delete" }),

  /** 上架 */
  publish: (scope: JobScope, id: string) =>
    request<null>({ url: `${manageBase(scope)}/${id}/publish`, method: "post" }),

  /** 下架 */
  close: (scope: JobScope, id: string) =>
    request<null>({ url: `${manageBase(scope)}/${id}/close`, method: "post" }),

  /** 上传公司头像（教师 / 管理员；返回地址，随职位保存提交 company_logo） */
  uploadCompanyLogo: (file: Blob): Promise<CompanyLogoResult> => {
    const form = new FormData();
    form.append("file", file, "logo.png");
    return request<CompanyLogoResult>({
      url: "/admin/company-logos",
      method: "post",
      data: form,
      headers: { "Content-Type": "multipart/form-data" }
    });
  }
};
