import { request } from "@/utils/request.ts";

export interface AdminUserItem {
  id: string;
  username: string;
  display_name: string;
  student_no: string;
  roles: string[];
  school_id: string;
  school: string;
  campus_id: string;
  campus: string;
  status: string;
  created_at: string;
}

export const usersAdminApi = {
  list: (params?: { keyword?: string; role?: string; page?: number; page_size?: number }) =>
    request<AdminUserItem[]>({ url: "/admin/users", method: "get", params }),
  detail: (id: string) =>
    request<AdminUserItem>({ url: `/admin/users/${id}`, method: "get" }),
  updateRoles: (id: string, roles: string[]) =>
    request({ url: `/admin/users/${id}/roles`, method: "patch", data: { roles } }),
  create: (data: Partial<AdminUserItem> & { password: string }) =>
    request<AdminUserItem>({ url: "/admin/users", method: "post", data }),
  update: (id: string, data: Partial<AdminUserItem>) =>
    request<AdminUserItem>({ url: `/admin/users/${id}`, method: "patch", data }),
  remove: (id: string) =>
    request({ url: `/admin/users/${id}`, method: "delete" })
};