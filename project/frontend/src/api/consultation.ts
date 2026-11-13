/**
 * 师生咨询 API —— 对接 Rust 后端 `/api/v1/chat/*`
 *
 * 与 `api/ai.ts` 的区别：
 * - AI 助手是「用户 ↔ 模型」，消息走 SSE 流式；
 * - 本模块是「学生 ↔ 教师」，消息走 REST 落库，实时提醒走 WS `chat.message`。
 */
import { request } from "@/utils/request.ts";

/** 咨询会话（列表项；`unread` 是当前登录用户视角的未读数） */
export interface ConsultationSession {
  id: string;
  student_id: string;
  student_name: string;
  /** 学生 / 教师头像（null = 未设置，前端回落首字母） */
  student_avatar: string | null;
  teacher_id: string;
  teacher_name: string;
  teacher_avatar: string | null;
  subject: string;
  status: "open" | "closed";
  last_message_at: string;
  last_message_preview: string;
  unread: number;
  created_at: string;
  /** 以下为学生档案，教师端信息卡使用 */
  student_no: string | null;
  grade: string | null;
  major: string | null;
  college: string | null;
  /** 最近一次非空简历审核意见，作为「咨询建议」兜底 */
  latest_review_comment: string | null;
}

/** 咨询消息 */
export interface ConsultationMessage {
  id: string;
  consultation_id: string;
  sender_id: string;
  sender_name: string;
  /** 发送者头像（null = 未设置） */
  sender_avatar: string | null;
  body: string;
  created_at: string;
}

/** 会话详情 */
export interface ConsultationDetail {
  session: ConsultationSession;
  messages: ConsultationMessage[];
  peer_unread: number;
}

/** 可咨询教师 */
export interface TeacherOption {
  id: string;
  name: string;
  college: string | null;
  avatar_url: string | null;
  /** 是否是我的指导老师（发起咨询时置顶分组） */
  is_advisor: boolean;
}

/** 我的会话列表（学生看老师，教师看学生） */
export const listConsultSessionsApi = (): Promise<ConsultationSession[]> => {
  return request<ConsultationSession[]>({ url: "/chat/sessions", method: "get" });
};

/** 可咨询教师列表 */
export const listConsultTeachersApi = (): Promise<TeacherOption[]> => {
  return request<TeacherOption[]>({ url: "/chat/teachers", method: "get" });
};

/** 学生发起咨询；已有进行中会话时后端复用并返回 `created=false` */
export const createConsultSessionApi = (payload: {
  teacher_id: string;
  subject?: string;
}): Promise<{ id: string; created: boolean }> => {
  return request<{ id: string; created: boolean }>({
    url: "/chat/sessions",
    method: "post",
    data: payload
  });
};

/** 会话详情（读取即把本人已读水位推到最新） */
export const getConsultSessionApi = (
  id: string,
  limit = 100
): Promise<ConsultationDetail> => {
  return request<ConsultationDetail>({
    url: `/chat/sessions/${id}`,
    method: "get",
    params: { limit }
  });
};

/** 发送消息（成功由后端推对方 WS 事件） */
export const sendConsultMessageApi = (payload: {
  session_id: string;
  body: string;
}): Promise<ConsultationMessage> => {
  return request<ConsultationMessage>({
    url: "/chat/messages",
    method: "post",
    data: payload
  });
};

/** 结束会话 */
export const closeConsultSessionApi = (id: string): Promise<void> => {
  return request<void>({ url: `/chat/sessions/${id}/close`, method: "post" });
};
