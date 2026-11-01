import { ref, reactive, computed } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import { type ChatSession, type ChatMessage } from "@/api/ai.ts";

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

/** 会话管理 composable */
export function useChatSession() {
  /** 会话列表 */
  const sessions = ref<ChatSession[]>([]);
  /** 当前会话 ID */
  const activeSessionId = ref<string>("");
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
      // 模拟数据
      sessions.value = [
        { id: "s1", title: "宿舍熄灯时间咨询", updated_at: new Date(Date.now() - 3600000).toISOString(), message_count: 4 },
        { id: "s2", title: "请假流程咨询", updated_at: new Date(Date.now() - 86400000).toISOString(), message_count: 6 },
        { id: "s3", title: "奖学金申请条件", updated_at: new Date(Date.now() - 259200000).toISOString(), message_count: 3 }
      ];
    } catch (e) {
      ElMessage.error("加载会话列表失败");
    }
  };

  /** 新建会话 */
  const createSession = async () => {
    try {
      // 模拟数据
      const s: ChatSession = {
        id: `s${Date.now()}`,
        title: "新对话",
        updated_at: new Date().toISOString(),
        message_count: 0
      };
      sessions.value.unshift(s);
      activeSessionId.value = s.id;
      messages.value = [];
    } catch (e) {
      ElMessage.error("新建会话失败");
    }
  };

  /** 切换会话 */
  const switchSession = async (id: string) => {
    if (id === activeSessionId.value) return;
    activeSessionId.value = id;
    try {
      // 模拟数据
      if (id === "s1") {
        messages.value = [
          { id: "m1", role: "user", content: "宿舍几点熄灯？", created_at: "" },
          {
            id: "m2",
            role: "assistant",
            content: "根据《学生宿舍管理规定》，宿舍熄灯时间为晚上 23:00。周末和节假日延长至 23:30。如因学习需要延长，可向宿管申请。",
            sources: [
              { doc_id: "d1", doc_name: "学生宿舍管理规定", clause: "第十二条", page: 8, snippet: "宿舍熄灯时间为晚上 23:00，周末及法定节假日可延长至 23:30。" }
            ],
            feedback: null,
            created_at: ""
          }
        ];
      } else if (id === "s2") {
        messages.value = [
          { id: "m3", role: "user", content: "如何请假？", created_at: "" },
          {
            id: "m4",
            role: "assistant",
            content: "请假需填写请假申请单，经辅导员审批。病假需附医院证明，事假需说明具体原因。3 天以内辅导员审批，3 天以上需学院审批。",
            pending_action: {
              action_type: "leave_apply",
              action_label: "是否为您发起请假申请？",
              summary: "已为您提取以下请假信息，请确认后提交申请。",
              fields: [
                { key: "type", label: "请假类型", value: "事假" },
                { key: "days", label: "请假天数", value: "1 天" },
                { key: "reason", label: "请假原因", value: "家中有事" }
              ]
            },
            feedback: null,
            created_at: ""
          }
        ];
        pendingSet.value.add("m4");
      } else {
        messages.value = [];
      }
    } catch (e) {
      ElMessage.error("加载会话失败");
    }
  };

  /** 清空所有会话 */
  const clearAllSessions = async () => {
    try {
      await ElMessageBox.confirm("确定清空所有会话吗？此操作不可恢复", "提示", { type: "warning" });
      sessions.value = [];
      activeSessionId.value = "";
      messages.value = [];
      ElMessage.success("已清空所有会话");
    } catch (e) {
      /* 取消 */
    }
  };

  /** 清空当前会话消息 */
  const clearMessages = async () => {
    try {
      await ElMessageBox.confirm("确定清空当前对话消息吗？", "提示", { type: "warning" });
      messages.value = [];
      ElMessage.success("已清空消息");
    } catch (e) {
      /* 取消 */
    }
  };

  /** 确认/取消待确认动作 */
  const confirmAction = async (msg: ChatMessage, confirmed: boolean) => {
    confirmedMap[msg.id] = true;
    if (confirmed) {
      ElMessage.success("已为您提交申请，可在我的申请中查看进度");
    } else {
      ElMessage.info("已取消");
    }
  };

  /** 点击反馈 */
  const handleFeedback = (msg: ChatMessage, type: "like" | "dislike") => {
    if (type === "dislike") {
      feedbackDialog.msg = msg;
      feedbackDialog.reason = "";
      feedbackDialog.visible = true;
      return;
    }
    msg.feedback = "like";
    ElMessage.success("感谢您的反馈");
  };

  /** 提交点踩反馈 */
  const handleFeedbackSubmit = async () => {
    if (!feedbackDialog.msg) return;
    feedbackDialog.msg.feedback = "dislike";
    feedbackDialog.msg.feedback_reason = feedbackDialog.reason;
    feedbackDialog.visible = false;
    ElMessage.success("感谢您的反馈");
  };

  return {
    sessions,
    activeSessionId,
    messages,
    confirmedMap,
    pendingSet,
    feedbackDialog,
    activeTitle,
    loadSessions,
    createSession,
    switchSession,
    clearAllSessions,
    clearMessages,
    confirmAction,
    handleFeedback,
    handleFeedbackSubmit
  };
}