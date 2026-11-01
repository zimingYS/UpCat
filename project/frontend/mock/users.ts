import { defineMock } from "vite-plugin-mock-dev-server";
import { ok, created } from "./_helper";

const users = [
  { id: "u001", username: "student", display_name: "陈思远", student_no: "2026010001", roles: ["student"], school_id: "s001", school: "示例大学", campus_id: "c001", campus: "主校区", status: "active", created_at: "2026-09-01T10:00:00Z" },
  { id: "u002", username: "service", display_name: "李服务", student_no: "", roles: ["service_admin"], school_id: "s001", school: "示例大学", campus_id: "c001", campus: "主校区", status: "active", created_at: "2026-09-01T10:05:00Z" },
  { id: "u003", username: "knowledge", display_name: "王知识", student_no: "", roles: ["knowledge_admin"], school_id: "s001", school: "示例大学", campus_id: "c001", campus: "主校区", status: "active", created_at: "2026-09-01T10:08:00Z" },
  { id: "u004", username: "admin", display_name: "张系统", student_no: "", roles: ["system_admin"], school_id: "s001", school: "示例大学", campus_id: "c001", campus: "主校区", status: "active", created_at: "2026-09-01T10:10:00Z" },
  { id: "u005", username: "stu002", display_name: "林晓彤", student_no: "2026010002", roles: ["student"], school_id: "s001", school: "示例大学", campus_id: "c002", campus: "分校区", status: "active", created_at: "2026-09-02T14:20:00Z" },
  { id: "u006", username: "stu003", display_name: "赵宇轩", student_no: "2026010003", roles: ["student"], school_id: "s001", school: "示例大学", campus_id: "c001", campus: "主校区", status: "disabled", created_at: "2026-09-03T09:15:00Z" }
];

export default defineMock([
  {
    url: "/api/v1/admin/users",
    method: "GET",
    body: (req) => {
      const keyword = (req.query.keyword as string) || "";
      const role = (req.query.role as string) || "";
      let list = users;
      if (keyword) list = list.filter(u => u.username.includes(keyword) || u.display_name.includes(keyword) || (u.student_no && u.student_no.includes(keyword)));
      if (role) list = list.filter(u => u.roles.includes(role));
      return ok({ total: list.length, items: list });
    }
  },
  {
    url: "/api/v1/admin/users",
    method: "POST",
    body: (req) => {
      const body = req.body as Record<string, unknown>;
      const item = { id: "u" + Date.now(), status: "active", created_at: new Date().toISOString(), student_no: "", ...body };
      users.push(item as any);
      return created(item);
    }
  },
  {
    url: "/api/v1/admin/users/:id",
    method: "GET",
    body: (req) => {
      const id = (req.params as { id: string }).id;
      return ok(users.find(u => u.id === id) ?? users[0]);
    }
  },
  {
    url: "/api/v1/admin/users/:id",
    method: "PATCH",
    body: (req) => {
      const id = (req.params as { id: string }).id;
      const body = req.body as Record<string, unknown>;
      const idx = users.findIndex(u => u.id === id);
      if (idx > -1) Object.assign(users[idx]!, body);
      return ok(users[idx] ?? null);
    }
  },
  {
    url: "/api/v1/admin/users/:id",
    method: "DELETE",
    body: (req) => {
      const id = (req.params as { id: string }).id;
      const idx = users.findIndex(u => u.id === id);
      if (idx > -1) users.splice(idx, 1);
      return ok({ id, deleted: true });
    }
  },
  {
    url: "/api/v1/admin/users/:id/roles",
    method: "PATCH",
    body: (req) => {
      const id = (req.params as { id: string }).id;
      const body = req.body as { roles: string[] };
      const user = users.find(u => u.id === id);
      if (user) user.roles = body.roles;
      return ok({ id, roles: body.roles, updated_at: new Date().toISOString() });
    }
  }
]);