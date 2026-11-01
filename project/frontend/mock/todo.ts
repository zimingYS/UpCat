import { defineMock } from "vite-plugin-mock-dev-server";
import { ok, noContent, created } from "./_helper";

const todoList = [
  { id: "t1", title: "提交国家奖学金申请表", source: "checklist", deadline: "2026-11-05", status: "pending" },
  { id: "t2", title: "英语六级报名缴费", source: "checklist", deadline: "2026-11-03", status: "pending" },
  { id: "t3", title: "确认宿舍空调维修结果", source: "checklist", deadline: "2026-11-02", status: "pending" },
  { id: "t4", title: "归还图书馆借阅书籍", source: "manual", deadline: "2026-11-04", status: "pending" },
  { id: "t5", title: "预约下周心理咨询", source: "manual", deadline: "2026-11-06", status: "pending" },
  { id: "t6", title: "提交在读证明申请", source: "checklist", deadline: "2026-10-28", status: "done" },
  { id: "t7", title: "完成期中教学评价", source: "checklist", deadline: "2026-10-30", status: "done" }
];

export default defineMock([
  { url: "/api/v1/todos/stats", method: "GET", body: ok({ today: 3, week: 7, done: 12 }) },
  { url: "/api/v1/todos", method: "GET", body: ok(todoList) },
  {
    url: "/api/v1/todos",
    method: "POST",
    response: (req, res) => {
      const body = req.body as { title: string; deadline: string };
      res.json(created({ id: `t${Date.now()}`, title: body.title, source: "manual", deadline: body.deadline, status: "pending" }));
    }
  },
  { url: "/api/v1/todos/:id/complete", method: "PUT", body: noContent() },
  { url: "/api/v1/todos/:id", method: "DELETE", body: noContent() }
]);