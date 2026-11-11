/**
 * 我的简历 API —— 学生端查看自己的简历
 * 对接 Rust 后端 /api/v1/me/resumes/*
 */
import { request } from "@/utils/request.ts";

/** 简历状态 */
export type ResumeStatus = "draft" | "pending" | "approved" | "needs_revision";

/** 简历来源 */
export type ResumeSource = "online" | "upload";

/** 简历记录（学生端视角，与后端 ResumeDto 对齐） */
export interface MyResume {
  id: string;
  student_id: string;
  student_name: string;
  student_no: string | null;
  major: string | null;
  grade: string | null;
  title: string;
  status: ResumeStatus;
  is_primary: boolean;
  source: ResumeSource;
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

export const myResumeApi = {
  /** 我的简历列表（按更新时间倒序） */
  list: () => request<MyResume[]>({ url: "/me/resumes", method: "get" }),

  /** 我的简历详情（含结构化正文） */
  detail: (id: string) => request<MyResume>({ url: `/me/resumes/${id}`, method: "get" }),

  /** 上传简历文件（PDF / Word），后端自动 AI 解析为结构化简历 */
  upload: (file: File, onProgress?: (percent: number) => void) => {
    const form = new FormData();
    form.append("file", file);
    return request<MyResume>({
      url: "/me/resumes/upload",
      method: "post",
      data: form,
      // 扫描件要走视觉 OCR（最多 3 页）+ 结构化两次模型调用，60s 不够
      timeout: 180000,
      headers: { "Content-Type": "multipart/form-data" },
      onUploadProgress: (e) => {
        if (onProgress && e.total) {
          onProgress(Math.round((e.loaded / e.total) * 100));
        }
      },
    });
  },

  /** 创建在线简历（draft 状态） */
  create: (title: string) =>
    request<MyResume>({ url: "/me/resumes", method: "post", data: { title } }),

  /** 更新简历标题和正文 */
  update: (id: string, title: string, content: Record<string, unknown>, isPrimary?: boolean) =>
    request<MyResume>({
      url: `/me/resumes/${id}`,
      method: "patch",
      data: { title, content, is_primary: isPrimary },
    }),

  /** 删除自己的简历 */
  remove: (id: string) =>
    request<void>({ url: `/me/resumes/${id}`, method: "delete" }),

  /** 提交审核（draft → pending） */
  submit: (id: string) =>
    request<MyResume>({ url: `/me/resumes/${id}/submit`, method: "post" }),

  /** 生成 / 刷新 AI 诊断建议（写回 content.ai，含 optimized_sections） */
  aiReview: (id: string) =>
    request<MyResume>({ url: `/me/resumes/${id}/ai-review`, method: "post" }),

  /** 设为默认简历 */
  setPrimary: (id: string) =>
    request<void>({ url: `/me/resumes/${id}/primary`, method: "post" }),
};