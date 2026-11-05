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
    request<void>({ url: `/admin/users/${id}`, method: "delete" }),
};