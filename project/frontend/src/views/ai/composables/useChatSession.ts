import { ref, reactive, computed } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage, ElMessageBox } from "element-plus";
import {
  clearChatSessionsApi,
  confirmActionApi,
  createChatSessionApi,
  deleteChatSessionApi,
  getChatSessionDetailApi,
  getChatSessionsApi,
  sendFeedbackApi,
  type ChatSession,
  type ChatMessage
} from "@/api/ai.ts";

/** 格式化时间 */
export const formatTime = (t: string): string => {
  if (!t) return "";
  const d = new Date(t);
  const now = new Date();
  const diff = now.getTime() - d.getTime();
  if (diff < 60000) return "刚刚";
  if (diff < 3600000) return `${Math.floor(diff / 60000)} 分钟前`;
  if (diff < 86400000) return `${Math.floor(diff / 3600000)} 小时前`;
  return `${d.getMonth() + 1}-${d.getDate()}`;
};

/**
 * 会话管理 composable —— 全部数据来自 `/api/v1/ai/sessions`。
 *
 * 落库在 Rust 侧：创建会话、切换会话读历史、发送消息后的助手回复都由后端写入
 * `chat_sessions` / `chat_messages`，这里只做视图状态与请求编排。
 */
export function useChatSession() {
  const { t } = useI18n();
  /** 会话列表 */
  const sessions = ref<ChatSession[]>([]);
  /** 当前会话 ID */
  const activeSessionId = ref<string>("");
  /** 正在删除的会话 ID（行内按钮转圈） */
  const deletingId = ref<string>("");
  /** 消息列表 */
  const messages = ref<ChatMessage[]>([]);
  /** 已确认消息映射 */
  const confirmedMap = reactive<Record<string, boolean>>({});
  /** 待确认消息集合（含已确认/取消的不再展示反馈） */
  const pendingSet = ref<Set<string>>(new Set());

  /** 反馈对话框 */
  const feedbackDialog = reactive<{ visible: boolean; reason: string; msg: ChatMessage | null }>({
    visible: false,
    reason: "",
    msg: null
  });

  /** 当前对话标题 */
  const activeTitle = computed(() => {
    const s = sessions.value.find((i) => i.id === activeSessionId.value);
    return s ? s.title : "新对话";
  });

  /** 加载会话列表 */
  const loadSessions = async () => {
    try {
      const result = await getChatSessionsApi();
      sessions.value = result.list;
    } catch {
      ElMessage.error(t("views.ai.studio.loadFailed"));
    }
  };

  /** 读取某个会话的历史消息 */
  const loadDetail = async (id: string) => {
    try {
      const detail = await getChatSessionDetailApi(id);
      messages.value = detail.messages;
      pendingSet.value = new Set(
        detail.messages.filter((item) => item.pending_action).map((item) => item.id)
      );
    } catch {
      messages.value = [];
      ElMessage.error(t("views.ai.studio.loadFailed"));
    }
  };

  /** 新建会话（后端生成 id，立即成为当前会话） */
  const createSession = async () => {
    try {
      const session = await createChatSessionApi();
      sessions.value.unshift(session);
      activeSessionId.value = session.id;
      messages.value = [];
    } catch {
      ElMessage.error(t("views.ai.studio.createFailed"));
    }
  };

  /** 切换会话：拉取该会话的历史消息 */
  const switchSession = async (id: string) => {
    if (id === activeSessionId.value) return;
    activeSessionId.value = id;
    await loadDetail(id);
  };

  /** 删除单个会话：删掉当前会话后自动落到下一条（没有则回到首页态） */
  const deleteSession = async (id: string) => {
    const target = sessions.value.find((item) => item.id === id);
    try {
      await ElMessageBox.confirm(
        t("views.ai.studio.confirmDelete", { title: target?.title ?? "" }),
        t("views.ai.studio.deleteSession"),
        {
          type: "warning",
          confirmButtonText: t("views.ai.studio.delete"),
          cancelButtonText: t("button.cancel")
        }
      );
    } catch {
      return; // 用户取消
    }
    deletingId.value = id;
    try {
      await deleteChatSessionApi(id);
      sessions.value = sessions.value.filter((item) => item.id !== id);
      if (activeSessionId.value === id) {
        const next = sessions.value[0];
        activeSessionId.value = next?.id ?? "";
        if (next) await loadDetail(next.id);
        else messages.value = [];
      }
      ElMessage.success(t("views.ai.studio.deleted"));
    } catch {
      ElMessage.error(t("views.ai.studio.deleteFailed"));
    } finally {
      deletingId.value = "";
    }
  };

  /** 清空所有会话 */
  const clearAllSessions = async () => {
    if (!sessions.value.length) return;
    try {
      await ElMessageBox.confirm(t("views.ai.studio.confirmClear"), t("views.ai.studio.clearAll"), {
        type: "warning",
        confirmButtonText: t("views.ai.studio.clear"),
        cancelButtonText: t("button.cancel")
      });
    } catch {
      return; // 用户取消
    }
    try {
      await clearChatSessionsApi();
      sessions.value = [];
      activeSessionId.value = "";
      messages.value = [];
      ElMessage.success(t("views.ai.studio.cleared"));
    } catch {
      ElMessage.error(t("views.ai.studio.clearFailed"));
    }
  };

  /**
   * 确认/取消待确认动作：真正调用后端 /ai/confirm。
   * 后端会校验消息归属与岗位有效性，成功后才创建投递；失败如实报错，不假装已提交。
   */
  const confirmAction = async (msg: ChatMessage, confirmed: boolean) => {
    const action = msg.pending_action;
    if (!action) return;
    const jobId = action.fields?.find((field) => field.key === "job_id")?.value;
    try {
      const result = await confirmActionApi({
        message_id: msg.id,
        confirmed,
        action_type: action.action_type,
        job_id: jobId
      });
      confirmedMap[msg.id] = true;
      pendingSet.value.delete(msg.id);
      msg.pending_action = undefined;
      if (confirmed) {
        ElMessage.success(result.message || "动作已确认执行");
      } else {
        ElMessage.info(result.message || "已取消");
      }
    } catch {
      ElMessage.error(confirmed ? "动作执行失败，请稍后重试" : "取消失败，请稍后重试");
    }
  };

  /** 点击反馈：点赞直接落库，失败回滚本地状态 */
  const handleFeedback = async (msg: ChatMessage, type: "like" | "dislike") => {
    if (type === "dislike") {
      feedbackDialog.msg = msg;
      feedbackDialog.reason = "";
      feedbackDialog.visible = true;
      return;
    }
    const previous = msg.feedback;
    msg.feedback = "like";
    try {
      await sendFeedbackApi({ message_id: msg.id, feedback: "like" });
      ElMessage.success("感谢您的反馈");
    } catch {
      msg.feedback = previous;
      ElMessage.error("反馈提交失败，请稍后重试");
    }
  };

  /** 提交点踩反馈：连同原因一起落库，失败回滚本地状态 */
  const handleFeedbackSubmit = async () => {
    const msg = feedbackDialog.msg;
    if (!msg) return;
    const previous = msg.feedback;
    const previousReason = msg.feedback_reason;
    const reason = feedbackDialog.reason;
    msg.feedback = "dislike";
    msg.feedback_reason = reason;
    try {
      await sendFeedbackApi({ message_id: msg.id, feedback: "dislike", reason });
      feedbackDialog.visible = false;
      ElMessage.success("感谢您的反馈");
    } catch {
      msg.feedback = previous;
      msg.feedback_reason = previousReason;
      ElMessage.error("反馈提交失败，请稍后重试");
    }
  };

  return {
    sessions,
    activeSessionId,
    deletingId,
    messages,
    confirmedMap,
    pendingSet,
    feedbackDialog,
    activeTitle,
    loadSessions,
    createSession,
    switchSession,
    deleteSession,
    clearAllSessions,
    confirmAction,
    handleFeedback,
    handleFeedbackSubmit
  };
}
