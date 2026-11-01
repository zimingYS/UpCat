import { defineMock } from "vite-plugin-mock-dev-server";
import { ok, noContent } from "./_helper";

const notices = [
  { id: "n1", title: "2026秋季学期学籍信息核对与证书补办通知", publisher: "教务处", publish_time: "2026-10-28", valid_from: "2026-10-28", valid_to: "2026-11-15", status: "active", is_read: false, content: "请各学院组织学生核对学籍信息...", read_count: 91 },
  { id: "n2", title: "本月差旅报销材料整理与集中审核通知", publisher: "财务处", publish_time: "2026-09-22", valid_from: "2026-09-22", valid_to: "2026-10-31", status: "active", is_read: false, content: "差旅报销需附齐发票原件...", read_count: 18 },
  { id: "n3", title: "秋季宿舍水电设施巡检与报修指引", publisher: "后勤处", publish_time: "2026-10-20", valid_from: "2026-10-20", valid_to: "2026-11-20", status: "active", is_read: true, content: "宿舍水电设施定期巡检...", read_count: 156 },
  { id: "n4", title: "关于2026年国庆节放假安排的通知", publisher: "校办", publish_time: "2026-09-28", valid_from: "2026-09-28", valid_to: "2026-10-08", status: "expired", is_read: true, content: "国庆节放假10月1日至7日...", read_count: 892 },
  { id: "n5", title: "第十二届校园文化艺术节开幕邀请", publisher: "团委", publish_time: "2026-10-26", valid_from: "2026-10-26", valid_to: "2026-11-26", status: "active", is_read: false, content: "艺术节将于11月5日开幕...", read_count: 234 }
];

export default defineMock([
  {
    url: "/api/v1/notices",
    method: "GET",
    response: (req, res) => {
      const keyword = (req.query.keyword as string) || "";
      const status = (req.query.status as string) || "";
      const page = parseInt((req.query.page as string) || "1", 10);
      const pageSize = parseInt((req.query.page_size as string) || "10", 10);
      let list = notices;
      if (keyword) list = list.filter((n) => n.title.includes(keyword));
      if (status && status !== "all") list = list.filter((n) => n.status === status);
      const total = list.length;
      const start = (page - 1) * pageSize;
      res.json(ok({ list: list.slice(start, start + pageSize), total }));
    }
  },
  {
    url: "/api/v1/notices/:id",
    method: "GET",
    response: (req, res) => {
      const id = (req.params as { id: string }).id;
      const found = notices.find((n) => n.id === id) ?? notices[0];
      res.json(ok(found));
    }
  },
  { url: "/api/v1/notices/:id/read", method: "POST", body: noContent() },
  {
    url: "/api/v1/notices/publishers",
    method: "GET",
    body: ok([
      { value: "教务处", label: "教务处" },
      { value: "财务处", label: "财务处" },
      { value: "后勤处", label: "后勤处" },
      { value: "校办", label: "校办" },
      { value: "团委", label: "团委" }
    ])
  }
]);