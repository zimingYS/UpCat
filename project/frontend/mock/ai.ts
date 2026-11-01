import { defineMock } from "vite-plugin-mock-dev-server";
import { ok, noContent, created } from "./_helper";

const sessions = [
  { id: "s1", title: "请假流程咨询", updated_at: "2026-10-31 09:30", message_count: 8 },
  { id: "s2", title: "奖学金申请条件", updated_at: "2026-10-28 20:15", message_count: 12 },
  { id: "s3", title: "宿舍调换政策", updated_at: "2026-10-25 14:48", message_count: 6 }
];

const mockReply = (q: string): string => {
  if (q.includes("请假")) return "请假需要先填写请假申请表，选择请假类型和时间段，提交后辅导员会进行审批。请假超过3天需院系领导审批。";
  if (q.includes("在读证明")) return "在读证明可在教务处在线申请，一般1个工作日内开具完成，可选择电子件或纸质件领取。";
  if (q.includes("报修")) return "宿舍报修可在办事大厅提交报修工单，选择报修类别、填写故障描述并上传照片，后勤处会在2个工作日内处理。";
  if (q.includes("奖学金")) return "国家奖学金需品学兼优，综合测评排名前5%，每年9月开放申请，评审周期约15天。";
  return "您好，我是校园AI办事顾问，可以帮您解答请假、证明开具、报修、奖学金等问题，请问有什么可以帮您？";
};

export default defineMock([
  { url: "/api/v1/ai/sessions", method: "GET", body: ok({ list: sessions, total: sessions.length }) },
  {
    url: "/api/v1/ai/sessions",
    method: "POST",
    response: (req, res) => {
      const body = req.body as { title?: string };
      res.json(created({ id: `s${Date.now()}`, title: body.title || "新对话", updated_at: new Date().toISOString().slice(0, 16).replace("T", " "), message_count: 0 }));
    }
  },
  {
    url: "/api/v1/ai/sessions/:id",
    method: "GET",
    response: (req, res) => {
      const id = (req.params as { id: string }).id;
      const s = sessions.find((i) => i.id === id) ?? sessions[0];
      res.json(ok({
        session: s,
        messages: [
          { id: "m1", role: "user", content: "请假需要哪些材料？", created_at: s.updated_at },
          { id: "m2", role: "assistant", content: mockReply("请假"), sources: [{ doc_id: "r2", doc_name: "学生请假与考勤管理办法", clause: "第五条", page: 1, snippet: "事假需辅导员审批" }], created_at: s.updated_at }
        ]
      }));
    }
  },
  { url: "/api/v1/ai/sessions/:id", method: "DELETE", body: noContent() },
  { url: "/api/v1/ai/sessions", method: "DELETE", body: noContent() },
  {
    url: "/api/v1/ai/chat/stream",
    method: "POST",
    response: (req, res) => {
      const body = req.body as { content: string };
      const reply = mockReply(body.content || "");
      res.setHeader("Content-Type", "text/event-stream");
      res.setHeader("Cache-Control", "no-cache");
      res.setHeader("Connection", "keep-alive");
      let i = 0;
      const timer = setInterval(() => {
        if (i < reply.length) {
          res.write(`data: ${JSON.stringify({ chunk: reply[i] })}\n\n`);
          i++;
        } else {
          clearInterval(timer);
          res.write(`data: ${JSON.stringify({ message: { id: `m${Date.now()}`, role: "assistant", content: reply, created_at: new Date().toISOString() } })}\n\n`);
          res.write("data: [DONE]\n\n");
          res.end();
        }
      }, 30);
    }
  },
  { url: "/api/v1/ai/feedback", method: "POST", body: noContent() },
  { url: "/api/v1/ai/confirm", method: "POST", body: noContent() }
]);