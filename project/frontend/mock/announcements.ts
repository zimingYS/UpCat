import { defineMock } from "vite-plugin-mock-dev-server";
import { ok, created } from "./_helper";

const items = [
  { id: "a1", title: "2026秋季学期学籍信息核对与证书补办通知", dept: "教务处", category: "教务", summary: "请各学院组织学生核对学籍信息...", priority: "high", is_read: false, published_at: "2026-10-28", view_count: 91 },
  { id: "a2", title: "本月差旅报销材料整理与集中审核通知", dept: "财务处", category: "财务", summary: "差旅报销需附齐发票原件...", priority: "normal", is_read: false, published_at: "2026-09-22", view_count: 18 },
  { id: "a3", title: "秋季宿舍水电设施巡检与报修指引", dept: "后勤处", category: "后勤", summary: "宿舍水电设施定期巡检...", priority: "normal", is_read: true, published_at: "2026-10-20", view_count: 156 },
  { id: "a4", title: "第十二届校园文化艺术节开幕邀请", dept: "团委", category: "活动", summary: "艺术节将于11月5日开幕...", priority: "low", is_read: false, published_at: "2026-10-26", view_count: 234 }
];

export default defineMock([
  {
    url: "/api/v1/announcements",
    method: "GET",
    response: (req, res) => {
      const keyword = (req.query.keyword as string) || "";
      const page = parseInt((req.query.page as string) || "1", 10);
      const pageSize = parseInt((req.query.page_size as string) || "10", 10);
      let list = items;
      if (keyword) list = list.filter((a) => a.title.includes(keyword));
      const total = list.length;
      const start = (page - 1) * pageSize;
      res.json(ok({ total, page, page_size: pageSize, items: list.slice(start, start + pageSize) }));
    }
  },
  {
    url: "/api/v1/announcements/:id",
    method: "GET",
    response: (req, res) => {
      const id = (req.params as { id: string }).id;
      const found = items.find((a) => a.id === id) ?? items[0];
      res.json(ok({ ...found, content: found.summary + "详细内容请见附件。", attachments: [], related: [] }));
    }
  },
  {
    url: "/api/v1/announcements/:id/read",
    method: "POST",
    response: (req, res) => {
      const id = (req.params as { id: string }).id;
      res.json(created({ id, is_read: true, read_at: new Date().toISOString() }));
    }
  }
]);