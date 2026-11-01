import { defineMock } from "vite-plugin-mock-dev-server";
import { ok } from "./_helper";

const mockList = [
  { id: "APP20261031001", type: "请假", title: "事假申请（11月3日）", status: "processing", submitted_at: "2026-10-31 09:12" },
  { id: "APP20261030002", type: "报修", title: "宿舍空调报修", status: "wait_confirm", submitted_at: "2026-10-30 14:35" },
  { id: "APP20261028003", type: "学籍", title: "在读证明开具", status: "done", submitted_at: "2026-10-28 10:20" },
  { id: "APP20261025004", type: "考试", title: "英语六级报名", status: "done", submitted_at: "2026-10-25 16:48" },
  { id: "APP20261020005", type: "奖助学金", title: "国家奖学金申请", status: "processing", submitted_at: "2026-10-20 11:05" },
  { id: "APP20261018006", type: "宿舍", title: "宿舍调换申请", status: "cancelled", submitted_at: "2026-10-18 08:30" },
  { id: "APP20261015007", type: "报修", title: "卫生间水管漏水报修", status: "done", submitted_at: "2026-10-15 21:10" },
  { id: "APP20261012008", type: "请假", title: "病假申请（10月13日）", status: "done", submitted_at: "2026-10-12 18:22" }
];

export default defineMock([
  {
    url: "/api/v1/applications",
    method: "GET",
    response: (req, res) => {
      const status = (req.query.status as string) || "all";
      const page = parseInt((req.query.page as string) || "1", 10);
      const pageSize = parseInt((req.query.page_size as string) || "10", 10);
      let list = mockList;
      if (status && status !== "all") list = mockList.filter((i) => i.status === status);
      const total = list.length;
      const start = (page - 1) * pageSize;
      res.json(ok({ list: list.slice(start, start + pageSize), total }));
    }
  },
  {
    url: "/api/v1/applications/:id",
    method: "GET",
    response: (req, res) => {
      const id = (req.params as { id: string }).id;
      const found = mockList.find((i) => i.id === id);
      res.json(
        ok({
          id,
          type: found?.type ?? "请假",
          title: found?.title ?? "申请详情",
          status: found?.status ?? "processing",
          submitted_at: found?.submitted_at ?? "",
          content: "因家中有事需请假一天，请假时间为11月3日全天，期间课程已与同学协调，望批准。",
          history: [
            { id: "h1", action: "提交申请", operator: "本人", time: found?.submitted_at ?? "2026-10-31 09:12", remark: "申请已提交，等待受理" },
            { id: "h2", action: "辅导员受理", operator: "刘老师", time: "2026-10-31 10:05", remark: "材料齐全，转院系审批" },
            { id: "h3", action: "院系审批中", operator: "教务处", time: "2026-10-31 11:30", remark: "等待院系领导审批" }
          ]
        })
      );
    }
  }
]);