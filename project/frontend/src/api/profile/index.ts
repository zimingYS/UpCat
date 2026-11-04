/**
 * 个人中心 API —— 资料、课程、工单
 * 资料对接 GET /me；工单对接 GET /repairs；课程对接 GET /schedule/week（均为后端已实现端点）
 * 对话历史 / 反馈记录后端未实现，保留原端点待后续对接
 */
import { request } from "@/utils/request.ts";
import { repairApi, type RepairTicket } from "@/api/repair/index.ts";

/** 用户基本信息（对齐后端 GET /me 的 MeData） */
export interface UserProfile {
  id: string;
  username: string;
  display_name: string;
  student_no: string | null;
  school_id: string | null;
  campus_id: string | null;
  college: string | null;
  major: string | null;
  grade: string | null;
  roles: string[];
}

/** 我的课程（对齐后端 CourseItemDto；学分字段后端无，展示为 —） */
export interface MyCourse {
  id: string;
  name: string;
  teacher: string;
  credit: string;
  classroom: string;
  schedule: string;
}

/** 我的工单（由 RepairTicket 映射） */
export interface MyTicket {
  id: string;
  title: string;
  type: string;
  status: string;
  created_at: string;
}

/** 对话会话（后端未实现，保留契约字段） */
export interface ChatSession {
  id: string;
  title: string;
  message_count: number;
  last_time: string;
}

/** 反馈记录（后端未实现，保留契约字段） */
export interface FeedbackItem {
  id: string;
  question: string;
  rating: string;
  remark: string;
  time: string;
}

/** 获取用户资料（GET /me） */
export const getProfileApi = (): Promise<UserProfile> => {
  return request<UserProfile>({ url: "/me", method: "get" });
};

/** 更新用户资料（后端 PATCH /me 未实现，当前显式 404；保留契约路径待对接） */
export const updateProfileApi = (data: Partial<Pick<UserProfile, "display_name">>): Promise<void> => {
  return request<void>({ url: "/me", method: "patch", data });
};

const REPAIR_STATUS_LABELS: Record<string, string> = {
  submitted: "待受理",
  accepted: "已受理",
  processing: "处理中",
  pending_confirmation: "待确认",
  completed: "已完成",
  rejected: "已退回",
  cancelled: "已取消"
};

const WEEKDAY_LABELS = ["", "一", "二", "三", "四", "五", "六", "日"];

/** 获取我的课程（GET /schedule/week，取本周课表） */
export const getMyCoursesApi = async (): Promise<MyCourse[]> => {
  const res = await request<{
    courses: Array<{
      id: string;
      course_name: string;
      weekday: number;
      start_section: number;
      end_section: number;
      classroom: string | null;
      teacher: string | null;
    }>;
  }>({ url: "/schedule/week", method: "get" });
  return (res.courses ?? []).map((c) => ({
    id: c.id,
    name: c.course_name,
    teacher: c.teacher || "—",
    credit: "—",
    classroom: c.classroom || "—",
    schedule: `周${WEEKDAY_LABELS[c.weekday] ?? c.weekday} 第${c.start_section}-${c.end_section}节`
  }));
};

/** 获取我的报修工单（GET /repairs，分类名经 /repair-categories 解析） */
export const getMyTicketsApi = async (): Promise<MyTicket[]> => {
  const [list, categories] = await Promise.all([
    request<{ items: RepairTicket[] }>({ url: "/repairs", method: "get" }),
    repairApi.categories()
  ]);
  const categoryMap = new Map((categories.items ?? []).map((c) => [c.id, c.name]));
  return (list.items ?? []).map((t) => ({
    id: t.ticket_no,
    title: `${t.building} ${t.room}`,
    type: categoryMap.get(t.category_id) ?? "报修",
    status: REPAIR_STATUS_LABELS[t.status] ?? t.status,
    created_at: t.created_at
  }));
};

/** 获取 AI 对话历史会话列表（后端未实现，保留原端点） */
export const getChatHistoryApi = (): Promise<ChatSession[]> => {
  return request<ChatSession[]>({ url: "/profile/chats", method: "get" });
};

/** 获取回答反馈记录（后端未实现，保留原端点） */
export const getFeedbackListApi = (): Promise<FeedbackItem[]> => {
  return request<FeedbackItem[]>({ url: "/profile/feedbacks", method: "get" });
};
