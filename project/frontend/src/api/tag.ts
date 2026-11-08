/**
 * 标签 API —— 对接 Rust 后端 /api/v1/tags
 *
 * 三端共用：
 * - 学生：院校列表按标签筛选（tag=slug）+ 院校卡片展示标签
 * - 教师：同上（只读）
 * - 管理员：标签增删改、给院校绑定标签（/admin/tags*）
 */
import { request } from "@/utils/request.ts";

/** 标签（管理端列表项，含引用计数） */
export interface Tag {
  id: string;
  name: string;
  /** 稳定标识，筛选传参用（kaoyan / baoyan / liuxue…） */
  slug: string;
  /** 标签分类：institution_tag / level / article_category */
  kind: string;
  color: string;
  sort: number;
  enabled: boolean;
  remark: string | null;
  /** 已关联院校数量 */
  usage: number;
}

/** 标签芯片（挂在院校上展示） */
export interface TagChip {
  id: string;
  name: string;
  slug: string;
  color: string;
}

/** 标签写入参数（新增/编辑共用） */
export interface TagPayload {
  name: string;
  slug: string;
  kind?: string;
  color?: string;
  sort?: number;
  enabled?: boolean;
  remark?: string | null;
}

export const tagApi = {
  /** 标签列表（三端可读；include_disabled 仅管理员生效；kind 过滤分类） */
  list: (includeDisabled = false, kind?: string) =>
    request<Tag[]>({ url: "/tags", method: "get", params: { include_disabled: includeDisabled, kind } }),

  /** 新建标签（slug 唯一） */
  create: (data: TagPayload) => request<string>({ url: "/admin/tags", method: "post", data }),

  /** 更新标签 */
  update: (id: string, data: TagPayload) =>
    request<null>({ url: `/admin/tags/${id}`, method: "put", data }),

  /** 删除标签（级联解除院校关联） */
  remove: (id: string) => request<null>({ url: `/admin/tags/${id}`, method: "delete" }),

  /** 覆盖式设置某院校的标签集合 */
  setInstitutionTags: (institutionId: string, tagIds: string[]) =>
    request<null>({
      url: `/admin/institutions/${institutionId}/tags`,
      method: "put",
      data: { tag_ids: tagIds }
    })
};
