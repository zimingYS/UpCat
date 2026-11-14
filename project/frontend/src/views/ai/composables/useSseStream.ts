import { reactive, ref, type Ref } from "vue";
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
  /** 智能联网搜索开关（缺省开启） */
  webSearch?: boolean;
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
    const meta = frame.meta as {
      intent?: string;
      model?: ChatMessage["model"];
      actions?: { label_key: string; path: string }[];
      tier?: string;
    };
    if (meta.intent) trace.intent = meta.intent;
    if (Array.isArray(meta.actions)) trace.actions = meta.actions;
    if (meta.tier) trace.tier = meta.tier;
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
 * 呈现节奏：执行过程卡片逐节点播放（`TraceCard`）与打字机**并行**——
 * 服务端每生成一小段就 SSE 推一帧，前端收到后立即按拟人节奏逐字追加，
 * 不等卡片播完（等完会把几百字积压成"一股脑"狂吐，正是要避免的效果）。
 */
export function useSseStream() {
  /** 加载状态（整轮：思考 + 输出，直到最后一个字落屏） */
  const loading = ref<boolean>(false);
  /** 当前流式控制器 */
  let abortController: AbortController | null = null;
  /** 当前打字循环的停止函数（中止时打断 rAF，避免残留帧继续吐字） */
  let stopTyping: (() => void) | null = null;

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

    /**
     * 助手消息必须建成**响应式代理**再入数组。
     *
     * 坑：`messages` 是 `ref<ChatMessage[]>`，push 进去的普通对象在数组里会被代理包装，
     * 但闭包若直接持有原始对象、改 `aiMsg.content`，就绕过了代理的 set 拦截器，
     * Vue 收不到通知 —— 整轮回答只在 `loading` 变化时渲染一次，那时已是全文，
     * 表现出来就是"文字一股脑全出来"。持有代理后，逐字赋值才能真正驱动视图。
     */
    const aiMsg = reactive<ChatMessage>({
      id: `m${Date.now() + 1}`,
      role: "assistant",
      content: "",
      feedback: null,
      trace: { nodes: [], citations: [] },
      streaming: false,
      phase: "thinking",
      created_at: new Date().toISOString()
    }) as ChatMessage;
    ctx.messages.value.push(aiMsg);
    ctx.onStreamStart?.(aiMsg.id);

    // ---- 打字机：rAF 驱动，逐帧推进；积压越多写得越快 ----
    // 不用 setTimeout 链：一是定时器精度差（1px 抖动），二是每吐一个字都会同时
    // 触发一次 DOM patch + 滚动，帧率不受控。改成 rAF 后与屏幕刷新对齐，
    // 每帧统一「推进文字 → 更新内容 → 滚动」一次。
    let displayed = "";
    let buffer = "";
    let streamEnded = false;
    let finished = false;
    let rafId = 0;
    let lastFrameAt = 0;
    /** 攒下的时间预算（ms），够一个字就吐 */
    let budget = 0;
    /** 句读 / 卡壳的剩余停顿（ms） */
    let pauseLeft = 0;

    const cancelFrame = () => {
      if (rafId) {
        cancelAnimationFrame(rafId);
        rafId = 0;
      }
    };

    const finishTyping = () => {
      if (finished) return;
      finished = true;
      cancelFrame();
      if (buffer) {
        displayed += buffer;
        buffer = "";
      }
      if (aiMsg.content !== displayed) aiMsg.content = displayed;
      aiMsg.streaming = false;
      aiMsg.phase = "done";
      loading.value = false;
      ctx.onTypingDone?.(aiMsg.id);
      ctx.onScroll();
    };

    /**
     * 拟人停顿：**只在已经追平生成速度时**才生效，积压时一律跳过——
     * 否则长回答被句读停顿和卡壳拖成几十秒，观感就是"加载很慢"。
     */
    const pauseOf = (char: string): number => {
      if ("。！？!?…".includes(char)) return 120 + Math.random() * 110;
      if (char === "\n") return 140 + Math.random() * 120;
      if ("，、；：,;:".includes(char)) return 45 + Math.random() * 45;
      return 0;
    };

    /**
     * 输出速率（字/秒）：连续自适应 —— 按"把当前积压在大约 0.6 秒内消化完"反推速度。
     *
     * 下限 56 cps 是关键：若没有下限，速率会随积压一起变小，永远追不平，
     * 尾部几十个字能磨掉两三秒（典型的"越到结尾越慢"）。
     * 上限 300 cps 与下方的「单帧 5 字」联动：300 = 5 字 × 60 帧，
     * 刚好略高于服务端实测的 264 cps，既能追平又不至于一帧刷一大片。
     */
    const rateOf = (pending: number): number => Math.min(300, Math.max(56, pending / 0.6));

    /** 单帧最多吐的字数：超过这个数就不是"逐字"，而是"成块刷新"了 */
    const MAX_CHARS_PER_FRAME = 5;

    const frame = (now: number) => {
      rafId = 0;
      if (finished) return;

      // 单帧最多折算 120ms：切后台再回来时不会一次喷出几百字
      const elapsed = lastFrameAt ? Math.min(now - lastFrameAt, 120) : 16;
      lastFrameAt = now;

      if (!buffer) {
        // 没有积压：流已结束就收尾，否则挂起等下一个 chunk 到达再启动
        if (streamEnded) {
          finishTyping();
          return;
        }
        lastFrameAt = 0;
        return;
      }

      const pending = buffer.length;
      let rate = rateOf(pending);
      // 流已结束但还积压着：拉到上限冲刺，别让用户盯着剩余文字干等
      if (streamEnded) rate = 300;

      if (pauseLeft > 0) {
        pauseLeft -= elapsed;
        rafId = requestAnimationFrame(frame);
        return;
      }

      const msPerChar = 1000 / rate;
      // 单帧封顶 5 字：既追得上积压（5×60=300 cps > 服务端 264 cps），
      // 又不会出现"一帧刷出一大段"的块状观感
      budget = Math.min(budget + elapsed, msPerChar * MAX_CHARS_PER_FRAME);
      let take = Math.floor(budget / msPerChar);
      if (take <= 0) {
        rafId = requestAnimationFrame(frame);
        return;
      }
      if (take > pending) take = pending;
      if (take > MAX_CHARS_PER_FRAME) take = MAX_CHARS_PER_FRAME;
      budget -= take * msPerChar;

      const slice = buffer.slice(0, take);
      buffer = buffer.slice(take);
      displayed += slice;
      aiMsg.content = displayed;
      ctx.onScroll();

      // 只在「流还在推、且没有积压」时插拟人停顿；收尾冲刺阶段不再停顿
      if (!streamEnded && buffer.length <= 24) {
        pauseLeft = pauseOf(slice[slice.length - 1] ?? "");
        if (Math.random() < 0.03) pauseLeft += 90 + Math.random() * 140;
      }

      rafId = requestAnimationFrame(frame);
    };

    const ensureFrame = () => {
      if (finished || rafId) return;
      rafId = requestAnimationFrame(frame);
    };

    /** 交给 abort() 用：中止时立刻停掉打字循环 */
    stopTyping = () => {
      finished = true;
      cancelFrame();
    };

    abortController = sendChatMessageApi(
      {
        session_id: ctx.activeSessionId.value || undefined,
        content: text,
        web_search: ctx.webSearch ?? true
      },
      (chunk: string) => {
        // 首个 chunk 到达即进入输出相位：文字与轨迹卡片并行呈现
        if (!displayed && !buffer) {
          aiMsg.phase = "typing";
          aiMsg.streaming = true;
        }
        buffer += chunk;
        ensureFrame();
      },
      (message: ChatMessage) => {
        streamEnded = true;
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
        ensureFrame();
        ctx.onFinish?.();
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
    stopTyping?.();
    stopTyping = null;
    if (abortController) {
      abortController.abort();
      abortController = null;
    }
    loading.value = false;
  };

  return {
    loading,
    sendMessage,
    abort
  };
}
