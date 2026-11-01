import { defineMock } from "vite-plugin-mock-dev-server";
import { ok, created } from "./_helper";

const categories = [
  { id: "rc1", name: "电器报修", description: "空调、风扇、灯具等电器故障", icon: "Tools", sla_hours: 48 },
  { id: "rc2", name: "水暖报修", description: "水管、龙头、暖气等水暖故障", icon: "WaterCup", sla_hours: 24 },
  { id: "rc3", name: "家具报修", description: "桌椅、床铺、门锁等家具损坏", icon: "Box", sla_hours: 72 },
  { id: "rc4", name: "网络报修", description: "网络不通、网线接口故障", icon: "Connection", sla_hours: 12 }
];

const tickets = [
  { id: "T20261030001", category_id: "rc1", category_name: "电器报修", title: "宿舍空调不制冷", description: "空调开到16度但不制冷，疑似缺氟", location: "3号楼402室", contact: "138****6688", priority: "normal", status: "processing", created_at: "2026-10-30 14:35", updated_at: "2026-10-30 16:20", assigned_to: "李师傅" },
  { id: "T20261015002", category_id: "rc2", category_name: "水暖报修", title: "卫生间水管漏水", description: "卫生间冷水管接口处漏水", location: "3号楼402室", contact: "138****6688", priority: "high", status: "closed", created_at: "2026-10-15 21:10", updated_at: "2026-10-16 10:30", assigned_to: "王师傅" },
  { id: "T20261008003", category_id: "rc3", category_name: "家具报修", title: "门锁损坏", description: "宿舍门锁无法正常开关", location: "3号楼402室", contact: "138****6688", priority: "normal", status: "closed", created_at: "2026-10-08 10:20", updated_at: "2026-10-08 15:00", assigned_to: "赵师傅" }
];

export default defineMock([
  { url: "/api/v1/repairs/categories", method: "GET", body: ok(categories) },
  {
    url: "/api/v1/repairs/tickets",
    method: "POST",
    response: (req, res) => {
      const body = req.body as { category_id: string; title: string; description: string; location: string; contact: string };
      const cat = categories.find((c) => c.id === body.category_id);
      res.json(created({
        id: `T${Date.now()}`, category_id: body.category_id, category_name: cat?.name ?? "",
        title: body.title, description: body.description, location: body.location, contact: body.contact,
        priority: "normal", status: "pending", created_at: new Date().toISOString().slice(0, 16).replace("T", " "),
        updated_at: new Date().toISOString().slice(0, 16).replace("T", " ")
      }));
    }
  },
  {
    url: "/api/v1/repairs/tickets/mine",
    method: "GET",
    response: (req, res) => {
      const status = (req.query.status as string) || "";
      const page = parseInt((req.query.page as string) || "1", 10);
      const pageSize = parseInt((req.query.page_size as string) || "10", 10);
      let list = tickets;
      if (status) list = list.filter((t) => t.status === status);
      res.json(ok({ total: list.length, page, page_size: pageSize, items: list.slice((page - 1) * pageSize, page * pageSize) }));
    }
  },
  {
    url: "/api/v1/repairs/tickets/:id",
    method: "GET",
    response: (req, res) => {
      const id = (req.params as { id: string }).id;
      res.json(ok(tickets.find((t) => t.id === id) ?? tickets[0]));
    }
  },
  {
    url: "/api/v1/repairs/tickets/:id/events",
    method: "GET",
    body: ok([
      { id: "e1", ticket_id: "T20261030001", event_type: "created", to_status: "pending", operator: "陈思远", remark: "工单创建", created_at: "2026-10-30 14:35" },
      { id: "e2", ticket_id: "T20261030001", event_type: "assigned", from_status: "pending", to_status: "processing", operator: "系统", remark: "分配给李师傅", created_at: "2026-10-30 16:20" }
    ])
  }
]);