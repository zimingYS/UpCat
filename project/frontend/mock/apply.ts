import { defineMock } from "vite-plugin-mock-dev-server";
import { ok, created } from "./_helper";

export default defineMock([
  {
    url: "/api/v1/applies/items/:id",
    method: "GET",
    response: (req, res) => {
      const id = (req.params as { id: string }).id;
      res.json(
        ok({
          id,
          title: "学生请假申请",
          icon: "Calendar",
          description: "事假、病假在线请假审批",
          process: ["填写申请表", "辅导员审批", "院系审批", "完成"],
          materials: ["请假申请书", "相关证明材料（病假需医院证明）"],
          notices: ["请提前至少1个工作日提交", "请假超过3天需院系审批"],
          fields: [
            { key: "leave_type", label: "请假类型", type: "select", required: true, options: [{ value: "personal", label: "事假" }, { value: "sick", label: "病假" }] },
            { key: "date_range", label: "请假时间", type: "daterange", required: true },
            { key: "reason", label: "请假事由", type: "textarea", required: true, max_length: 500 },
            { key: "attachment", label: "附件", type: "upload", accept: ".pdf,.jpg,.png", multiple: false }
          ],
          estimate_days: 2
        })
      );
    }
  },
  {
    url: "/api/v1/applies",
    method: "POST",
    response: (req, res) => {
      const body = req.body as { item_id: string };
      res.json(
        created({
          apply_no: `APP${Date.now()}`,
          estimate_finish_time: new Date(Date.now() + 2 * 864e5).toISOString().slice(0, 16).replace("T", " "),
          track_url: `/mine`
        })
      );
      void body;
    }
  },
  {
    url: "/api/v1/applies/:id/track",
    method: "GET",
    body: ok([
      { id: "s1", title: "填写申请表", description: "申请人填写请假申请表", status: "done", time: "2026-10-31 09:12" },
      { id: "s2", title: "辅导员审批", description: "辅导员审核申请材料", status: "done", time: "2026-10-31 10:05" },
      { id: "s3", title: "院系审批", description: "院系领导审批", status: "current", time: "2026-10-31 11:30" },
      { id: "s4", title: "完成", description: "审批完成，通知申请人", status: "pending" }
    ])
  },
  {
    url: "/api/v1/applies/items/:id/faqs",
    method: "GET",
    body: ok([
      { id: "q1", question: "请假需要提前多久提交？", answer: "建议至少提前1个工作日提交，以便辅导员及时审批。" },
      { id: "q2", question: "病假需要什么证明材料？", answer: "病假需提供医院诊断证明或就诊记录。" },
      { id: "q3", question: "请假超过3天怎么办？", answer: "请假超过3天需院系领导审批，流程会自动流转。" }
    ])
  }
]);