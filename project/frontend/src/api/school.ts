/**
 * 院校专业库 API —— 对接 Rust 后端 /api/v1/institutions
 *
 * 三端共用：
 * - 学生：浏览 / 筛选 / 收藏（POST /institutions/{id}/favorite toggle）
 * - 教师：浏览 / 筛选（只读）
 * - 管理员：院校与专业的增删改（/admin/institutions*）
 */
import { request } from "@/utils/request.ts";
import type { TagChip } from "@/api/tag.ts";

/** 院校摘要（列表项） */
export interface InstitutionSummary {
  id: string;
  name: string;
  /** 校徽相对路径（/school-logos/*），null = 未设置 */
  logo_url: string | null;
  province: string | null;
  city: string | null;
  level: string;
  intro: string | null;
  /** 学校官网（编辑时回填） */
  website: string | null;
  favorited: boolean;
  /** 近三年最好录取位次（越小越好），可能为空 */
  min_rank: number | null;
  min_rank_year: number | null;
  /** 院校标签（考研 / 保研 / 留学…） */
  tags: TagChip[];
  /** 招生专业数（管理端列表列） */
  major_count: number;
  /** 分数线组数（不同年份×升学类型组合） */
  line_groups: number;
}

/** 院校分页列表 */
export interface InstitutionList {
  items: InstitutionSummary[];
  total: number;
  page: number;
  page_size: number;
}

/** 专业摘要（详情页卡片） */
export interface MajorSummary {
  id: string;
  name: string;
  category: string | null;
  /** 学位类型（学硕 / 专硕…） */
  degree_type: string | null;
  intro: string | null;
  keywords: string[];
  latest_min_rank: number | null;
  latest_year: number | null;
  /** 分数线条数 */
  admission_count: number;
  /** 更新日期（YYYY-MM-DD） */
  updated_at: string | null;
}

/** 院校详情（含专业） */
export interface InstitutionDetail {
  id: string;
  name: string;
  /** 校徽相对路径 */
  logo_url: string | null;
  province: string | null;
  city: string | null;
  level: string;
  website: string | null;
  intro: string | null;
  favorited: boolean;
  tags: TagChip[];
  majors: MajorSummary[];
}

/** 历年录取数据（一行 = 某专业某年的一条录取记录） */
export interface AdmissionRecord {
  id: string;
  major_id: string;
  year: number;
  /** 历史字段：该条数据的招生路径标记。院校路径归属请以 institution.tags 为准。 */
  exam_type: string;
  min_score: number | null;
  max_score: number | null;
  min_rank: number | null;
  max_rank: number | null;
  plan_count: number | null;
  applied_count: number | null;
  /** 录取人数（报录比 = 报名 / 录取 前端实时计算） */
  admitted_count: number | null;
  /** 备注（海外记 GPA / 语言要求） */
  note: string | null;
}

/** 管理端页头统计（层次页签计数 + 地区下拉数据源） */
export interface InstitutionAdminStats {
  total: number;
  l985: number;
  l211: number;
  double_first_class: number;
  double_non: number;
  overseas: number;
  provinces: string[];
}

/** 分数线整组替换单行 */
export interface AdmissionLinePayload {
  year: number;
  /** kaoyan / baoyan / liuxue */
  exam_type: string;
  min_score?: number | null;
  applied_count?: number | null;
  admitted_count?: number | null;
  note?: string | null;
}

export interface InstitutionListParams {
  keyword?: string;
  province?: string;
  level?: string;
  /** 标签 slug（院校升学路径归属，三端筛选统一用这个） */
  tag?: string;
  /** 仅看收藏（后端可选支持） */
  favorite?: boolean;
  page?: number;
  page_size?: number;
}

/** 院校写入参数（管理员新增/编辑共用） */
export interface InstitutionPayload {
  name: string;
  logo_url?: string | null;
  province?: string | null;
  city?: string | null;
  level?: string;
  website?: string | null;
  intro?: string | null;
}

export const institutionApi = {
  /** 分页筛选院校列表（登录即可） */
  list: (params: InstitutionListParams) =>
    request<InstitutionList>({ url: "/institutions", method: "get", params }),

  /** 院校详情（含专业与最近位次） */
  detail: (id: string) =>
    request<InstitutionDetail>({ url: `/institutions/${id}`, method: "get" }),

  /** 某专业历年录取数据 */
  admissions: (majorId: string) =>
    request<AdmissionRecord[]>({ url: `/majors/${majorId}/admissions`, method: "get" }),

  /** 收藏 / 取消收藏（toggle），返回操作后的收藏状态 */
  toggleFavorite: (id: string) =>
    request<{ favorited: boolean }>({ url: `/institutions/${id}/favorite`, method: "post" }),

  /** 当前用户收藏列表 */
  favorites: () =>
    request<InstitutionSummary[]>({ url: "/me/study-targets", method: "get" }),

  // ---- 管理员 ----

  /** 新建院校（名称唯一） */
  create: (data: InstitutionPayload) =>
    request<string>({ url: "/admin/institutions", method: "post", data }),

  /** 更新院校 */
  update: (id: string, data: InstitutionPayload) =>
    request<null>({ url: `/admin/institutions/${id}`, method: "put", data }),

  /** 删除院校（级联删除其专业与分数线） */
  remove: (id: string) =>
    request<null>({ url: `/admin/institutions/${id}`, method: "delete" }),

  /** 新建专业 */
  createMajor: (data: {
    institution_id: string;
    name: string;
    category?: string;
    degree_type?: string;
    keywords?: string[];
    intro?: string;
  }) =>
    request<string>({
      url: `/admin/institutions/${data.institution_id}/majors`,
      method: "post",
      data
    }),

  /** 更新专业（不改所属院校） */
  updateMajor: (
    id: string,
    data: {
      name: string;
      category?: string | null;
      degree_type?: string | null;
      keywords?: string[];
      intro?: string | null;
    }
  ) => request<null>({ url: `/admin/majors/${id}`, method: "put", data }),

  /** 删除专业 */
  removeMajor: (id: string) =>
    request<null>({ url: `/admin/majors/${id}`, method: "delete" }),

  /** 整组替换某专业历年分数线 */
  replaceAdmissions: (majorId: string, lines: AdmissionLinePayload[]) =>
    request<null>({ url: `/admin/majors/${majorId}/admissions`, method: "put", data: lines }),

  /** 管理端页头统计 */
  adminStats: () =>
    request<InstitutionAdminStats>({ url: "/admin/institutions/stats", method: "get" })
};
