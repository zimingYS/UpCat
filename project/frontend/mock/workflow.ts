import { defineMock } from "vite-plugin-mock-dev-server";
import { ok, created } from "./_helper";

const workflows = [
  { id: "w1", code: "LEAVE", name: "学生请假流程", description: "事假/病假在线审批", dept: "学生处", category: "考勤", sla_hours: 48, status: "active", created_at: "2024-03-01", updated_at: "2024-03-01", steps: [{ index: 0, name: "填写申请表", description: "学生填写请假申请" }, { index: 1, name: "辅导员审批", approver_role: "counselor" }, { index: 2, name: "院系审批", approver_role: "dean" }] },
  { id: "w2", code: "CERT", name: "在读证明开具", description: "在线申请开具在读证明", dept: "教务处", category: "学籍", sla_hours: 24, status: "active", created_at: "2024-09-01", updated_at: "2024-09-01", steps: [{ index: 0, name: "提交申请" }, { index: 1, name: "教务处开具", approver_role: "admin" }] },
  { id: "w3", code: "REPAIR", name: "宿舍报修流程", description: "宿舍设施报修", dept: "后勤处", category: "宿舍", sla_hours: 48, status: "active", created_at: "2024-09-01", updated_at: "2024-09-01", steps: [{ index: 0, name: "提交报修" }, { index: 1, name: "派单" }, { index: 2, name: "维修" }, { index: 3, name: "确认完成" }] }
];

const checklists = [
  { id: "cl1", title: "国家奖学金申请材料", workflow_id: "w1", workflow_name: "学生请假流程", status: "in_progress", due_at: "2026-11-05", priority: "high", created_at: "2026-10-28", updated_at: "2026-10-30", items: [{ id: "ci1", checklist_id: "cl1", label: "申请表", type: "file", required: true, done: true }, { id: "ci2", checklist_id: "cl1", label: "成绩单", type: "file", required: true, done: false }] },
  { id: "cl2", title: "英语六级报名", workflow_id: "w1", workflow_name: "学生请假流程", status: "pending", due_at: "2026-11-03", priority: "normal", created_at: "2026-10-25", updated_at: "2026-10-25", items: [{ id: "ci3", checklist_id: "cl2", label: "缴费", type: "boolean", required: true, done: false }] }
];

export default defineMock([
  {
    url: "/api/v1/workflows",
    method: "GET",
    response: (req, res) => {
      const keyword = (req.query.keyword as string) || "";
      const page = parseInt((req.query.page as string) || "1", 10);
      const pageSize = parseInt((req.query.page_size as string) || "10", 10);
      let list = workflows;
      if (keyword) list = list.filter((w) => w.name.includes(keyword));
      res.json(ok({ total: list.length, page, page_size: pageSize, items: list.slice((page - 1) * pageSize, page * pageSize) }));
    }
  },
  {
    url: "/api/v1/workflows/:id",
    method: "GET",
    response: (req, res) => {
      const id = (req.params as { id: string }).id;
      res.json(ok(workflows.find((w) => w.id === id) ?? workflows[0]));
    }
  },
  { url: "/api/v1/checklists/mine", method: "GET", body: ok(checklists) },
  {
    url: "/api/v1/checklists",
    method: "POST",
    response: (req, res) => {
      const body = req.body as { workflow_id: string; title?: string };
      res.json(created({ id: `cl${Date.now()}`, title: body.title || "新建清单", workflow_id: body.workflow_id, status: "pending", priority: "normal", created_at: new Date().toISOString(), updated_at: new Date().toISOString(), items: [] }));
    }
  },
  {
    url: "/api/v1/checklist-items/:id",
    method: "PATCH",
    response: (req, res) => {
      const id = (req.params as { id: string }).id;
      const body = req.body as { done?: boolean };
      res.json(ok({ id, checklist_id: "cl1", label: "待办项", type: "boolean", required: true, done: body.done ?? false }));
    }
  }
]);