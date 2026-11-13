/**
 * 用户管理 API —— 管理端用户 CRUD
 * 对接 Rust 后端 /api/v1/admin/users/*
 */
import { request } from "@/utils/request.ts";

export interface UserItem {
  id: string;
  username: string;
  display_name: string | null;
  student_no: string | null;
  roles: string[];
  email: string | null;
  phone: string | null;
  status: string;
  /** 头像相对路径，null = 未设置 */
  avatar_url: string | null;
  created_at: string;
}

export interface UserListResponse {
  items: UserItem[];
  total: number;
}

export interface UserListQuery {
  search?: string;
  role?: string;
  status?: string;
  page?: number;
  page_size?: number;
}

export interface CreateUserPayload {
  username: string;
  display_name?: string;
  password: string;
  roles: string[];
  student_no?: string;
  email?: string;
  phone?: string;
}

export interface UpdateUserPayload {
  display_name?: string;
  password?: string;
  roles?: string[];
  student_no?: string;
  email?: string;
  phone?: string;
}

export const userManageApi = {
  list: (params: UserListQuery) =>
    request<UserListResponse>({ url: "/admin/users", method: "get", params }),
  create: (data: CreateUserPayload) =>
    request<UserItem>({ url: "/admin/users", method: "post", data }),
  update: (id: string, data: UpdateUserPayload) =>
    request<UserItem>({ url: `/admin/users/${id}`, method: "put", data }),
  toggleStatus: (id: string) =>
    request<UserItem>({ url: `/admin/users/${id}/toggle-status`, method: "patch" }),
  delete: (id: string) =>
    request<void>({ url: `/admin/users/${id}`, method: "delete" })
};

// ---- 学生名单与去向（账号 + 学籍 + 去向登记只读视图） ----

export interface StudentItem {
  user_id: string;
  username: string;
  display_name: string | null;
  student_no: string | null;
  grade: string | null;
  major: string | null;
  college: string | null;
  class_name: string | null;
  gpa: number | null;
  status: string;
  /** 头像相对路径，null = 未设置 */
  avatar_url: string | null;
  /** 指导老师账号 id / 显示名；null = 未分配 */
  advisor_id: string | null;
  advisor_name: string | null;
  /** 去向登记状态：pending / confirmed；null = 未登记 */
  dest_status: "pending" | "confirmed" | null;
  /** 去向摘要（如「字节跳动」/「武汉大学」）；未登记 null */
  dest_summary: string | null;
  /** 去向类别：employment / further_study / job_hunting */
  dest_kind: "employment" | "further_study" | "job_hunting" | null;
  created_at: string;
}

export interface StudentSummary {
  /** 全站学生总数（不随筛选变化） */
  total: number;
  /** 账号状态正常的学生数 */
  active: number;
  /** 已填写 GPA 的学生数 */
  with_gpa: number;
  /** 全站平均 GPA，无数据时为 0 */
  avg_gpa: number;
  /** 去向待确认人数 */
  dest_pending: number;
  /** 去向已确认人数 */
  dest_confirmed: number;
  /** 未登记去向人数 */
  dest_unregistered: number;
  /** 当前口径下的班级数 */
  classes: number;
}

export interface StudentListResponse {
  items: StudentItem[];
  /** 当前筛选条件下的总数 */
  total: number;
  /** 年级筛选项 */
  grades: string[];
  /** 班级筛选项 */
  classes: string[];
  summary: StudentSummary;
}

export interface StudentListQuery {
  search?: string;
  grade?: string;
  class_name?: string;
  /** 去向登记状态：pending / confirmed / none（未登记） */
  dest_status?: string;
  status?: string;
  page?: number;
  page_size?: number;
}

export interface StudyTargetItem {
  kind: string;
  status: string;
  note: string | null;
  institution_name: string | null;
  created_at: string;
}

export interface DestinationInfo {
  kind: "further_study" | "employment" | "job_hunting";
  status: "pending" | "confirmed" | "rejected";
  company: string | null;
  institution_name: string | null;
  position: string | null;
  reject_reason: string | null;
  confirmed_at: string | null;
  updated_at: string;
}

export interface StudentDetail {
  user_id: string;
  username: string;
  display_name: string | null;
  email: string | null;
  phone: string | null;
  /** 头像相对路径，null = 未设置 */
  avatar_url: string | null;
  /** 指导老师账号 id / 显示名；null = 未分配 */
  advisor_id: string | null;
  advisor_name: string | null;
  student_no: string | null;
  grade: string | null;
  class_name: string | null;
  major: string | null;
  college: string | null;
  gpa: number | null;
  goal_direction: string | null;
  skill_tags: string[];
  bio: string | null;
  /** 最近一次霍兰德测评代码（如 IRC）；未测评 null */
  holland_code: string | null;
  targets: StudyTargetItem[];
  destination: DestinationInfo | null;
}

/** 指导老师选项（分配下拉） */
export interface TeacherOption {
  id: string;
  username: string;
  display_name: string | null;
  avatar_url: string | null;
  /** 当前名下学生数 */
  student_count: number;
}

export const studentApi = {
  list: (params: StudentListQuery) =>
    request<StudentListResponse>({ url: "/admin/students", method: "get", params }),
  /** 学生详情聚合（学籍 + 测评 + 升学目标 + 去向） */
  detail: (userId: string) =>
    request<StudentDetail>({ url: `/admin/students/${userId}`, method: "get" }),
  /** 管理员给学生发站内信 */
  notify: (userId: string, data: { title: string; content: string }) =>
    request<void>({ url: `/admin/students/${userId}/notify`, method: "post", data }),
  /** 教师账号列表（含名下学生数） */
  teachers: () => request<TeacherOption[]>({ url: "/admin/teachers", method: "get" }),
  /** 分配 / 改派 / 解除指导老师（advisorId 传 null = 解除） */
  assignAdvisor: (userId: string, advisorId: string | null) =>
    request<void>({
      url: `/admin/students/${userId}/advisor`,
      method: "put",
      data: { advisor_id: advisorId },
    }),
  /** 按「年级 + 班级」批量分配指导老师（班主任制），返回受影响学生数 */
  assignClassAdvisor: (data: { grade: string; class_name: string; advisor_id: string | null }) =>
    request<{ updated: number }>({ url: "/admin/classes/advisor", method: "put", data })
};

/** 教师端：只看本人名下学生，返回结构与管理端一致 */
export const teacherStudentApi = {
  list: (params: StudentListQuery) =>
    request<StudentListResponse>({ url: "/teacher/students", method: "get", params }),
  detail: (userId: string) =>
    request<StudentDetail>({ url: `/teacher/students/${userId}`, method: "get" }),
  /** 教师给本人名下学生发站内信（后端校验指导关系，越权 403） */
  notify: (userId: string, data: { title: string; content: string }) =>
    request<void>({ url: `/teacher/students/${userId}/notify`, method: "post", data })
};
