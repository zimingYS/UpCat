import { ref, type Ref } from "vue";
import { sendChatMessageApi, type ChatMessage } from "@/api/ai.ts";

/** 发送消息上下文 */
interface SendMessageContext {
  messages: Ref<ChatMessage[]>;
  pendingSet: Ref<Set<string>>;
  activeSessionId: Ref<string>;
  ensureSession: () => Promise<void>;
  onScroll: () => void;
}

/** SSE 流式接收 composable */
export function useSseStream() {
  /** 加载状态 */
  const loading = ref<boolean>(false);
  /** 当前流式控制器 */
  let abortController: AbortController | null = null;
  /** 当前 SSE 累积内容 */
  let streamingContent = "";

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
      created_at: new Date().toISOString()
    };
    ctx.messages.value.push(aiMsg);
    streamingContent = "";

    abortController = sendChatMessageApi(
      { session_id: ctx.activeSessionId.value || undefined, content: text },
      (chunk: string) => {
        streamingContent += chunk;
        aiMsg.content = streamingContent;
        ctx.onScroll();
      },
      (message: ChatMessage) => {
        aiMsg.content = message.content || streamingContent;
        if (message.pending_action) {
          aiMsg.pending_action = message.pending_action;
          ctx.pendingSet.value.add(aiMsg.id);
        }
        loading.value = false;
        ctx.onScroll();
      },
      (err: Error) => {
        loading.value = false;
        aiMsg.content = `请求失败：${err.message}`;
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
    loading.value = false;
  };

  return {
    loading,
    sendMessage,
    abort
  };
}