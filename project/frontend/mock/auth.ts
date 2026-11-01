import { defineMock } from "vite-plugin-mock-dev-server";
import { ok, created } from "./_helper";

/** Mock 用户表（密码仅用于演示，真实环境由后端 Argon2 校验） */
const MOCK_USERS = [
  { username: "student", password: "student123", id: "u001", display_name: "陈思远", roles: ["student"], school_id: "s001", campus_id: "c001", student_no: "2026010001" },
  { username: "service", password: "service123", id: "u002", display_name: "李服务", roles: ["service_admin"], school_id: "s001", campus_id: "c001" },
  { username: "knowledge", password: "knowledge123", id: "u003", display_name: "王知识", roles: ["knowledge_admin"], school_id: "s001", campus_id: "c001" },
  { username: "admin", password: "admin123", id: "u004", display_name: "张系统", roles: ["system_admin"], school_id: "s001", campus_id: "c001" }
];

export default defineMock([
  {
    url: "/api/v1/auth/captcha",
    method: "GET",
    body: ok({
      code_key: "mock-captcha-key",
      captcha_picture:
        "data:image/svg+xml;base64," +
        Buffer.from(
          '<svg xmlns="http://www.w3.org/2000/svg" width="120" height="40"><rect width="120" height="40" fill="#f0f2f5"/><text x="30" y="28" font-size="24" fill="#333">8362</text></svg>'
        ).toString("base64")
    })
  },
  {
    url: "/api/v1/auth/login",
    method: "POST",
    body: (req) => {
      const body = req.body as { username?: string; password?: string };
      const user = MOCK_USERS.find(u => u.username === body.username && u.password === body.password);
      if (!user) {
        return { code: 401, error_code: "INVALID_CREDENTIALS", message: "用户名或密码错误", data: null };
      }
      return ok({
        access_token: "mock-token-" + user.username + "-" + Date.now(),
        token_type: "Bearer",
        expires_at: new Date(Date.now() + 7 * 864e5).toISOString(),
        user: {
          id: user.id,
          username: user.username,
          display_name: user.display_name,
          roles: user.roles,
          school_id: user.school_id,
          campus_id: user.campus_id,
          student_no: (user as any).student_no || null
        }
      });
    }
  },
  {
    url: "/api/v1/auth/register",
    method: "POST",
    body: (req) => {
      const body = req.body as { username?: string };
      return created({ id: "u" + Date.now(), username: body.username || "newuser" });
    }
  }
]);