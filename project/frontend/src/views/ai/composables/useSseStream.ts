import { ref, type Ref } from "vue";
import {
  sendChatMessageApi,
  type ChatCitation,
  type ChatMessage,
  type ChatTrace,
  type SchoolCard,
  type TraceNode
} from "@/api/ai.ts";

/** 发送消息上下文 */
interface SendMessageContext {
  messages: Ref<ChatMessage[]>;
  pendingSet: Ref<Set<string>>;
  activeSessionId: Ref<string>;
  ensureSession: () => Promise<void>;
  onScroll: () => void;
  /** 助手消息占位创建后回调（拿到本次流式消息的 id） */
  onStreamStart?: (messageId: string) => void;
  /** 打字机吐完最后一个字后回调 */
  onTypingDone?: (messageId: string) => void;
  /** 收尾消息已落库后回调，用于刷新会话列表的标题与条数 */
  onFinish?: () => void;
}

/** 节点事件合并：同名的 start/end 合成一条，状态只前进 */
const applyNode = (trace: ChatTrace, incoming: TraceNode): void => {
  let existing: TraceNode | undefined;
  for (let i = trace.nodes.length - 1; i >= 0; i -= 1) {
    if (trace.nodes[i]?.node === incoming.node) {
      existing = trace.nodes[i];
      break;
    }
  }
  if (!existing) {
    trace.nodes.push({ ...incoming });
    return;
  }
  existing.label = incoming.label || existing.label;
  if (incoming.status === "start") {
    existing.status = "start";
    existing.elapsed_ms = undefined;
    return;
  }
  existing.status = incoming.status;
  existing.elapsed_ms = incoming.elapsed_ms ?? existing.elapsed_ms;
  existing.detail = incoming.detail ?? existing.detail;
};

/** 把 meta/node/citation 轨迹帧累积进消息的 trace 对象 */
const applyTraceFrame = (trace: ChatTrace, frame: Record<string, unknown>, msg: ChatMessage): void => {
  if (frame.meta) {
    const meta = frame.meta as { intent?: string; model?: ChatMessage["model"] };
    if (meta.intent) trace.intent = meta.intent;
    if (meta.model?.provider && meta.model?.name) msg.model = meta.model;
    return;
  }
  if (frame.node) {
    applyNode(trace, frame.node as TraceNode);
    return;
  }
  if (frame.citation) {
    trace.citations.push(frame.citation as ChatCitation);
    return;
  }
  if (frame.schools) {
    msg.schools = frame.schools as SchoolCard[];
  }
};

/**
 * SSE 流式接收 composable。
 *
 * 呈现节奏由两层节拍组成，二者都**不改变事件时序**，只改变「什么时候给用户看」：
 * 1. 执行过程卡片逐节点播放（`TraceCard`），播完调用 `startTyping(id)`；
 * 2. 文字用打字机吐字（18ms 一拍，积压越多吐得越快）。
 * 卡片没播完之前，即使 chunk 已经到齐也只进缓冲区，避免「思考和回答同时糊上来」。
 */
export function useSseStream() {
  /** 加载状态（整轮：思考 + 输出，直到最后一个字落屏） */
  const loading = ref<boolean>(false);
  /** 当前流式控制器 */
  let abortController: AbortController | null = null;
  /** 等待卡片播放完成的打字机启动器：messageId → 启动函数 */
  const typingStarters = new Map<string, () => void>();

  /** 执行过程卡片播完后调用：放行该条消息的打字机 */
  const startTyping = (messageId: string) => {
    typingStarters.get(messageId)?.();
  };

  /** 发送消息 */
  const sendMessage = async (text: string, ctx: SendMessageContext) => {
    if (!text || loading.value) return;

    if (!ctx.activeSessionId.value) {
      await ctx.ensureSession();
    }

    const userMsg: ChatMessage = {
      id: `m${Date.now()}`,
      role: "user",
      content: text,
      phase: "done",
      created_at: new Date().toISOString()
    };
    ctx.messages.value.push(userMsg);
    loading.value = true;
    ctx.onScroll();

    const aiMsg: ChatMessage = {
      id: `m${Date.now() + 1}`,
      role: "assistant",
      content: "",
      feedback: null,
      trace: { nodes: [], citations: [] },
      streaming: false,
      phase: "thinking",
      created_at: new Date().toISOString()
    };
    ctx.messages.value.push(aiMsg);
    ctx.onStreamStart?.(aiMsg.id);

    // ---- 打字机：先攒后吐，卡片播完才放行 ----
    let displayed = "";
    let buffer = "";
    let streamEnded = false;
    let allowTyping = false;
    let finished = false;
    let timer: number | null = null;

    const stopTimer = () => {
      if (timer !== null) {
        window.clearInterval(timer);
        timer = null;
      }
    };

    const finishTyping = () => {
      if (finished) return;
      finished = true;
      stopTimer();
      aiMsg.streaming = false;
      aiMsg.phase = "done";
      loading.value = false;
      typingStarters.delete(aiMsg.id);
      ctx.onTypingDone?.(aiMsg.id);
      ctx.onScroll();
    };

    /** 积压越多一次吐得越多，既不会卡住也不会「瞬间全出」 */
    const stepSize = (backlog: number): number => {
      if (backlog > 320) return 4;
      if (backlog > 160) return 3;
      if (backlog > 60) return 2;
      return 1;
    };

    const pump = () => {
      if (!allowTyping || finished) return;
      if (!buffer) {
        if (streamEnded) finishTyping();
        return;
      }
      const step = stepSize(buffer.length);
      displayed += buffer.slice(0, step);
      buffer = buffer.slice(step);
      aiMsg.content = displayed;
      ctx.onScroll();
    };

    const ensureTimer = () => {
      if (!allowTyping) return;
      if (timer === null) timer = window.setInterval(pump, 18);
    };

    typingStarters.set(aiMsg.id, () => {
      if (allowTyping || finished) return;
      allowTyping = true;
      aiMsg.phase = "typing";
      aiMsg.streaming = true;
      ensureTimer();
      pump();
    });

    abortController = sendChatMessageApi(
      { session_id: ctx.activeSessionId.value || undefined, content: text },
      (chunk: string) => {
        buffer += chunk;
        ensureTimer();
      },
      (message: ChatMessage) => {
        streamEnded = true;
        // 流结束：卡片停止"执行中"并落定最后一条，随后放行打字机
        if (aiMsg.phase === "thinking") aiMsg.phase = "typing";
        if (message.sources?.length) aiMsg.sources = message.sources;
        if (message.model) aiMsg.model = message.model;
        if (message.pending_action) {
          aiMsg.pending_action = message.pending_action;
          ctx.pendingSet.value.add(aiMsg.id);
        }
        // 收尾帧带全文：只用来补差（上游没给 chunk 或做过校正），绝不整段覆盖
        const full = message.content || "";
        if (full.length > displayed.length + buffer.length) {
          buffer = full.slice(displayed.length);
        }
        const answer = aiMsg.trace?.nodes.find((node) => node.node === "answer");
        if (answer && answer.status === "start") answer.status = "end";
        ensureTimer();
        ctx.onFinish?.();
        // 兜底：卡片组件异常/已卸载时不会回调 settled，1.6s 后自动放行
        window.setTimeout(() => typingStarters.get(aiMsg.id)?.(), 1600);
      },
      (err: Error) => {
        streamEnded = true;
        buffer = "";
        displayed = `请求失败：${err.message}`;
        aiMsg.content = displayed;
        finishTyping();
        ctx.onFinish?.();
      },
      (frame: Record<string, unknown>) => {
        if (aiMsg.trace) applyTraceFrame(aiMsg.trace, frame, aiMsg);
        ctx.onScroll();
      }
    );
  };

  /** 中止当前流式请求 */
  const abort = () => {
    if (abortController) {
      abortController.abort();
      abortController = null;
    }
    typingStarters.clear();
    loading.value = false;
  };

  return {
    loading,
    sendMessage,
    startTyping,
    abort
  };
}
