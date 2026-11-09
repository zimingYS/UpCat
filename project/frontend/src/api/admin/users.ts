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
  school_id: string | null;
  school_name: string | null;
  status: string;
  created_at: string;
}

export interface UserListResponse {
  items: UserItem[];
  total: number;
}

export interface UserListQuery {
  search?: string;
  role?: string;
  page?: number;
  page_size?: number;
}

export interface CreateUserPayload {
  username: string;
  display_name?: string;
  password: string;
  roles: string[];
  student_no?: string;
  school_id?: string;
}

export interface UpdateUserPayload {
  display_name?: string;
  password?: string;
  roles?: string[];
  student_no?: string;
  school_id?: string;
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

// ---- 学生名单（账号 + 学生档案只读视图） ----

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
  school_name: string | null;
  status: string;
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
}

export interface StudentListResponse {
  items: StudentItem[];
  /** 当前筛选条件下的总数 */
  total: number;
  /** 年级筛选项 */
  grades: string[];
  summary: StudentSummary;
}

export interface StudentListQuery {
  search?: string;
  grade?: string;
  status?: string;
  page?: number;
  page_size?: number;
}

export const studentApi = {
  list: (params: StudentListQuery) =>
    request<StudentListResponse>({ url: "/admin/students", method: "get", params })
};