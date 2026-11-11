/**
 * 个人中心 API —— 资料、课程、工单
 * 资料对接 GET /me；工单对接 GET /repairs；课程对接 GET /schedule/week（均为后端已实现端点）
 * 对话历史 / 反馈记录后端未实现，保留原端点待后续对接
 */
import { request } from "@/utils/request.ts";
import { repairApi, type RepairTicket } from "@/api/repair/index.ts";
import { REPAIR_STATUS_DICT } from "@/dict/repair-status.ts";
import { WEEKDAY_LABELS } from "@/dict/common.ts";

/** 用户基本信息（对齐后端 GET /me 的 MeData） */
export interface UserProfile {
  id: string;
  username: string;
  display_name: string;
  student_no: string | null;
  college: string | null;
  major: string | null;
  grade: string | null;
  /** 班级（学籍档案抽屉） */
  class_name: string | null;
  /** GPA（4 分制，文本承载） */
  gpa: string | null;
  /** 目标方向：employ / kaoyan / baoyan / abroad / undecided */
  goal_direction: string | null;
  /** 已选技能标签 slug 列表（字典见 tags kind=skill） */
  skill_tags: string[];
  /** 指导老师显示名（管理端分配，学生只读）；null = 未分配 */
  advisor_name: string | null;
  /** 头像相对路径（内置头像库或上传头像），null = 未设置 */
  avatar_url: string | null;
  email: string | null;
  phone: string | null;
  gender: string | null;
  age: number | null;
  bio: string | null;
  /** 注册时间（RFC3339），个人中心「账户概览」用 */
  created_at: string | null;
  roles: string[];
}

/** 学籍档案写入（抽屉保存；字段缺省 = 不修改，空串 = 清空） */
export interface StudentFilePatch {
  student_no?: string;
  grade?: string;
  class_name?: string;
  major?: string;
  gpa?: string;
  goal_direction?: string;
  /** 整体替换技能标签（空数组清空） */
  skill_tags?: string[];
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

/** 更新用户资料（PATCH /me；字段缺省 = 不修改，空串 = 清空；学籍字段写入 student_profiles） */
export interface ProfilePatchResult {
  email: string | null;
  phone: string | null;
  gender: string | null;
  age: number | null;
  bio: string | null;
  student_no?: string | null;
  grade?: string | null;
  class_name?: string | null;
  major?: string | null;
  gpa?: string | null;
  goal_direction?: string | null;
  skill_tags?: string[];
}

export const updateProfileApi = (
  data: Partial<Pick<UserProfile, "display_name" | "email" | "phone" | "gender" | "age" | "bio">> & StudentFilePatch
): Promise<ProfilePatchResult> => {
  return request({ url: "/me", method: "patch", data });
};

/** 修改密码（POST /me/password） */
export const changePasswordApi = (oldPassword: string, newPassword: string): Promise<void> => {
  return request({ url: "/me/password", method: "post", data: { old_password: oldPassword, new_password: newPassword } });
};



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
    status: REPAIR_STATUS_DICT[t.status as keyof typeof REPAIR_STATUS_DICT]?.label ?? t.status,
    created_at: t.created_at
  }));
};

/** 我的收藏（GET /me/study-targets，kind='favorite' 的院校） */
export interface MyFavorite {
  id: string;
  name: string;
  favorited_at: string;
}

/** 获取 AI 对话历史会话列表（GET /ai/sessions） */
export const getChatHistoryApi = async (): Promise<ChatSession[]> => {
  const res = await request<{ list: Array<{ id: string; title: string; message_count: number; updated_at: string }> }>({
    url: "/ai/sessions",
    method: "get"
  });
  return (res.list ?? []).map((item) => ({
    id: item.id,
    title: item.title,
    message_count: item.message_count,
    last_time: item.updated_at
  }));
};

/** 获取回答反馈记录（GET /me/feedbacks，粒度到消息） */
export const getFeedbackListApi = async (): Promise<FeedbackItem[]> => {
  const res = await request<{ items: Array<{ message_id: string; session_title: string | null; rating: string; remark: string; content_preview: string | null; created_at: string }> }>({
    url: "/me/feedbacks",
    method: "get"
  });
  return (res.items ?? []).map((item) => ({
    id: item.message_id,
    question: item.session_title ? `【${item.session_title}】${item.content_preview ?? ""}` : (item.content_preview ?? ""),
    rating: item.rating,
    remark: item.remark,
    time: item.created_at
  }));
};
