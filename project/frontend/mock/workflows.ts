import { defineMock } from "vite-plugin-mock-dev-server";
import { ok, created } from "./_helper";

const workflows = [
  { id: "w1", name: "请假申请", code: "leave", department: "教务处", cycle: "3个工作日", process: "1.填写请假申请表\n2.提交证明材料\n3.辅导员审批\n4.教务处备案", materials: ["请假申请表", "证明材料（病假需医院证明）"], status: "published" },
  { id: "w2", name: "在读证明开具", code: "cert", department: "教务处", cycle: "1个工作日", process: "1.在线提交申请\n2.教务处审核\n3.到教务处领取", materials: ["身份证复印件", "申请表"], status: "published" },
  { id: "w3", name: "宿舍报修", code: "repair", department: "后勤处", cycle: "2个工作日", process: "1.填写报修单\n2.后勤派工\n3.维修完成确认", materials: ["报修单"], status: "published" },
  { id: "w4", name: "奖学金申请", code: "scholar", department: "学生处", cycle: "15个工作日", process: "1.填写申请表\n2.提交成绩单\n3.学院初审\n4.学校终审", materials: ["申请表", "成绩单", "家庭情况说明"], status: "draft" },
  { id: "w5", name: "毕业证明补办", code: "grad-cert", department: "教务处", cycle: "5个工作日", process: "1.提交申请\n2.审核学籍\n3.补发证明", materials: ["身份证", "申请表"], status: "withdrawn" }
];

export default defineMock([
  {
    url: "/api/v1/admin/workflows",
    method: "GET",
    body: (req) => {
      const keyword = (req.query.keyword as string) || "";
      const status = (req.query.status as string) || "";
      let list = workflows;
      if (keyword) list = list.filter(w => w.name.includes(keyword));
      if (status) list = list.filter(w => w.status === status);
      return ok({ total: list.length, items: list });
    }
  },
  {
    url: "/api/v1/admin/workflows",
    method: "POST",
    body: (req) => {
      const body = req.body as Record<string, unknown>;
      const item = { id: "w" + Date.now(), status: "draft", ...body };
      workflows.push(item as any);
      return created(item);
    }
  },
  {
    url: "/api/v1/admin/workflows/:id",
    method: "PATCH",
    body: (req) => {
      const id = (req.params as { id: string }).id;
      const body = req.body as Record<string, unknown>;
      const idx = workflows.findIndex(w => w.id === id);
      if (idx > -1) Object.assign(workflows[idx]!, body);
      return ok(workflows[idx] ?? null);
    }
  },
  {
    url: "/api/v1/admin/workflows/:id/publish",
    method: "POST",
    body: (req) => {
      const id = (req.params as { id: string }).id;
      const w = workflows.find(w => w.id === id);
      if (w) w.status = "published";
      return ok({ id, status: "published" });
    }
  }
]);