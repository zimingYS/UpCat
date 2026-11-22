/**
 * AI 效果评估 API —— 管理端
 * 对接 Rust 后端 /api/v1/admin/feedback/stats
 *
 * 数据来自全站对话反馈（点赞/点踩），用于模型效果评估面板。
 */
import { request } from "@/utils/request.ts";

export interface FeedbackDayCount {
  /** YYYY-MM-DD */
  day: string;
  likes: number;
  dislikes: number;
}

export interface FeedbackRemarkCount {
  remark: string;
  count: number;
}

export interface FeedbackStats {
  total: number;
  likes: number;
  dislikes: number;
  /** 满意度 0~1 */
  satisfaction: number;
  last_7d: number;
  last_30d: number;
  daily: FeedbackDayCount[];
  top_remarks: FeedbackRemarkCount[];
}

export const feedbackApi = {
  /** 全站反馈效果聚合（仅管理员）。 */
  stats() {
    return request<FeedbackStats>({ url: "/admin/feedback/stats", method: "get" });
  },
};
