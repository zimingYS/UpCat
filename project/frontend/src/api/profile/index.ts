/**
 * 个人中心 API —— 资料、课程、工单、对话、反馈
 * 对接 Rust 后端 /api/v1/profile/*（dev 环境由 mock 拦截，生产走同源代理）
 */
import { request } from "@/utils/request.ts";

/** 用户基本信息 */
export interface UserProfile {
  id: string;
  avatar: string;
  name: string;
  student_no: string;
  school: string;
  college: string;
  major: string;
  grade: string;
  nickname: string;
  phone: string;
  email: string;
}

/** 我的课程 */
export interface MyCourse {
  id: string;
  name: string;
  teacher: string;
  credit: number;
  classroom: string;
  schedule: string;
}

/** 我的工单 */
export interface MyTicket {
  id: string;
  title: string;
  type: string;
  status: string;
  created_at: string;
}

/** 对话会话 */
export interface ChatSession {
  id: string;
  title: string;
  message_count: number;
  last_time: string;
}

/** 反馈记录 */
export interface FeedbackItem {
  id: string;
  question: string;
  rating: string;
  remark: string;
  time: string;
}

/** 获取用户资料 */
export const getProfileApi = (): Promise<UserProfile> => {
  return request<UserProfile>({ url: "/profile", method: "get" });
};

/** 更新用户资料（昵称/手机/邮箱） */
export const updateProfileApi = (data: Partial<Pick<UserProfile, "nickname" | "phone" | "email">>): Promise<void> => {
  return request<void>({ url: "/profile", method: "put", data });
};

/** 获取我的课程（本学期） */
export const getMyCoursesApi = (): Promise<MyCourse[]> => {
  return request<MyCourse[]>({ url: "/profile/courses", method: "get" });
};

/** 获取我的报修工单 */
export const getMyTicketsApi = (): Promise<MyTicket[]> => {
  return request<MyTicket[]>({ url: "/profile/tickets", method: "get" });
};

/** 获取 AI 对话历史会话列表 */
export const getChatHistoryApi = (): Promise<ChatSession[]> => {
  return request<ChatSession[]>({ url: "/profile/chats", method: "get" });
};

/** 获取回答反馈记录 */
export const getFeedbackListApi = (): Promise<FeedbackItem[]> => {
  return request<FeedbackItem[]>({ url: "/profile/feedbacks", method: "get" });
};