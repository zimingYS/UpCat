import { defineMock } from "vite-plugin-mock-dev-server";
import { ok, created } from "./_helper";

const conversations = [
  { id: "conv1", title: "请假流程咨询", summary: "关于请假的咨询", message_count: 8, last_message_at: "2026-10-31 09:30", created_at: "2026-10-31 09:00" },
  { id: "conv2", title: "奖学金申请条件", summary: "奖学金申请条件咨询", message_count: 12, last_message_at: "2026-10-28 20:15", created_at: "2026-10-28 20:00" }
];

export default defineMock([
  {
    url: "/api/v1/assistant/chat",
    method: "POST",
    response: (req, res) => {
      const body = req.body as { message: string };
      const reply = `您好，关于"${body.message}"的问题，这是模拟回复。具体办理流程请参考相关制度文件或前往办事大厅提交申请。`;
      res.setHeader("Content-Type", "text/event-stream");
      res.setHeader("Cache-Control", "no-cache");
      res.setHeader("Connection", "keep-alive");
      let i = 0;
      const timer = setInterval(() => {
        if (i < reply.length) {
          res.write(`event: token\ndata: ${JSON.stringify({ token: reply[i] })}\n\n`);
          i++;
        } else {
          clearInterval(timer);
          res.write(`event: done\ndata: ${JSON.stringify({ message_id: "m" + Date.now() })}\n\n`);
          res.end();
        }
      }, 30);
    }
  },
  { url: "/api/v1/assistant/conversations", method: "GET", body: ok(conversations) },
  {
    url: "/api/v1/assistant/conversations/:id/messages",
    method: "GET",
    response: (req, res) => {
      const id = (req.params as { id: string }).id;
      res.json(ok({
        conversation_id: id,
        messages: [
          { id: "m1", conversation_id: id, role: "user", content: "请假需要哪些材料？", created_at: "2026-10-31 09:05" },
          { id: "m2", conversation_id: id, role: "assistant", content: "请假需要填写请假申请表，病假还需提供医院证明。", created_at: "2026-10-31 09:06" }
        ]
      }));
    }
  },
  {
    url: "/api/v1/assistant/actions/:id/confirm",
    method: "POST",
    response: (req, res) => {
      const id = (req.params as { id: string }).id;
      res.json(created({ action_id: id, status: "executed", message: "操作已执行" }));
    }
  },
  {
    url: "/api/v1/assistant/actions/:id/cancel",
    method: "POST",
    response: (req, res) => {
      const id = (req.params as { id: string }).id;
      res.json(created({ action_id: id, status: "cancelled", message: "操作已取消" }));
    }
  },
  { url: "/api/v1/assistant/feedback", method: "POST", body: created({ id: "fb" + Date.now(), success: true }) }
]);