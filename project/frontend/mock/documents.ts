import { defineMock } from "vite-plugin-mock-dev-server";
import { ok } from "./_helper";

const items = [
  { id: "d1", title: "学生学籍管理规定", category_id: "c1", category_name: "学籍", dept: "教务处", summary: "为规范学生学籍管理...", file_type: "pdf", effective_at: "2024-09-01", status: "published", view_count: 1280, created_at: "2024-08-20", updated_at: "2024-08-20", tags: ["学籍", "注册"] },
  { id: "d2", title: "学生请假与考勤管理办法", category_id: "c2", category_name: "考勤", dept: "学生处", summary: "学生请假需提前申请...", file_type: "pdf", effective_at: "2024-03-01", status: "published", view_count: 860, created_at: "2024-02-15", updated_at: "2024-02-15", tags: ["请假", "考勤"] },
  { id: "d3", title: "学生宿舍管理规定", category_id: "c3", category_name: "宿舍", dept: "后勤处", summary: "宿舍管理遵循...", file_type: "pdf", effective_at: "2024-09-01", status: "published", view_count: 1890, created_at: "2024-08-25", updated_at: "2024-08-25", tags: ["宿舍", "报修"] },
  { id: "d4", title: "国家奖学金评审办法", category_id: "c4", category_name: "奖助学金", dept: "学工部", summary: "国家奖学金评审...", file_type: "pdf", effective_at: "2024-09-15", status: "published", view_count: 410, created_at: "2024-09-01", updated_at: "2024-09-01", tags: ["奖学金"] },
  { id: "d5", title: "考试管理规定（旧版）", category_id: "c5", category_name: "考试", dept: "教务处", summary: "考试管理...", file_type: "pdf", effective_at: "2023-09-01", status: "archived", view_count: 320, created_at: "2023-08-20", updated_at: "2023-08-20", tags: ["考试"] }
];

export default defineMock([
  {
    url: "/api/v1/documents",
    method: "GET",
    response: (req, res) => {
      const keyword = (req.query.keyword as string) || "";
      const page = parseInt((req.query.page as string) || "1", 10);
      const pageSize = parseInt((req.query.page_size as string) || "10", 10);
      let list = items;
      if (keyword) list = list.filter((d) => d.title.includes(keyword));
      const total = list.length;
      const start = (page - 1) * pageSize;
      res.json(ok({ total, page, page_size: pageSize, items: list.slice(start, start + pageSize) }));
    }
  },
  {
    url: "/api/v1/documents/:id",
    method: "GET",
    response: (req, res) => {
      const id = (req.params as { id: string }).id;
      res.json(ok({ ...(items.find((d) => d.id === id) ?? items[0]), content: "文档详细内容...", attachments: [], related: [] }));
    }
  },
  {
    url: "/api/v1/documents/search",
    method: "POST",
    response: (req, res) => {
      const body = req.body as { query: string };
      const q = body.query || "";
      const hits = items.filter((d) => d.title.includes(q) || d.summary.includes(q)).map((d) => ({ id: d.id, title: d.title, summary: d.summary, score: 0.9, highlight: q, category_name: d.category_name, dept: d.dept }));
      res.json(ok({ total: hits.length, took_ms: 5, hits }));
    }
  }
]);