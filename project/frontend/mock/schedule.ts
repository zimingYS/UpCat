import { defineMock } from "vite-plugin-mock-dev-server";
import { ok, created } from "./_helper";

const courses = [
  { id: "c1", title: "高等数学(上)", weekday: 1, start_period: 1, end_period: 2, location: "教A-301", teacher: "张明远", color: "#409EFF" },
  { id: "c2", title: "高等数学(上)", weekday: 3, start_period: 1, end_period: 2, location: "教A-301", teacher: "张明远", color: "#409EFF" },
  { id: "c3", title: "大学英语(精读)", weekday: 2, start_period: 3, end_period: 4, location: "外语楼-205", teacher: "李文静", color: "#67C23A" },
  { id: "c4", title: "大学英语(精读)", weekday: 4, start_period: 3, end_period: 4, location: "外语楼-205", teacher: "李文静", color: "#67C23A" },
  { id: "c5", title: "数据结构", weekday: 1, start_period: 5, end_period: 6, location: "信息楼-412", teacher: "王建国", color: "#E6A23C" },
  { id: "c6", title: "数据结构", weekday: 5, start_period: 5, end_period: 6, location: "信息楼-412", teacher: "王建国", color: "#E6A23C" },
  { id: "c7", title: "线性代数", weekday: 3, start_period: 7, end_period: 8, location: "教B-118", teacher: "赵雪梅", color: "#F56C6C" },
  { id: "c8", title: "计算机组成原理", weekday: 2, start_period: 1, end_period: 2, location: "信息楼-308", teacher: "孙志强", color: "#909399" },
  { id: "c9", title: "计算机组成原理", weekday: 4, start_period: 1, end_period: 2, location: "信息楼-308", teacher: "孙志强", color: "#909399" }
];

export default defineMock([
  {
    url: "/api/v1/schedule/today",
    method: "GET",
    body: ok({
      date: "2026-11-01",
      courses: courses.filter((c) => c.weekday === 7),
      events: [{ id: "e1", title: "提交国家奖学金申请表", start_at: "2026-11-05 23:59", end_at: "2026-11-05 23:59", type: "deadline" }]
    })
  },
  { url: "/api/v1/schedule/week", method: "GET", body: ok({ week: 9, courses, events: [] }) },
  {
    url: "/api/v1/schedule/courses",
    method: "POST",
    response: (req, res) => {
      const body = req.body as { title: string; weekday: number; start_period: number; end_period: number; location: string; teacher: string };
      res.json(created({ id: `c${Date.now()}`, ...body, color: "#409EFF" }));
    }
  },
  { url: "/api/v1/schedule/import", method: "POST", body: ok({ imported: 9, skipped: 0, failed: 0 }) }
]);