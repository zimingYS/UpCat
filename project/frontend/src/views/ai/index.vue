<template>
  <div class="p-16px ai-page">
    <el-row :gutter="16" class="h-full">
      <!-- 左侧：会话列表 30% -->
      <el-col :xs="24" :sm="24" :md="7" :lg="7" :xl="7" class="h-full">
        <el-card class="ai-session-card h-full" shadow="never">
          <template #header>
            <div class="flex flex-items-center flex-justify-between">
              <span class="ai-card-title">会话列表</span>
              <el-button type="primary" size="small" :icon="Plus" @click="handleNewSession">新建对话</el-button>
            </div>
          </template>
          <div class="ai-session-list">
            <div
              v-for="item in sessions"
              :key="item.id"
              class="ai-session-item"
              :class="{ 'is-active': item.id === activeSessionId }"
              @click="handleSwitchSession(item.id)"
            >
              <div class="ai-session-title">{{ item.title }}</div>
              <div class="ai-session-meta">
                <span>{{ formatTime(item.updated_at) }}</span>
                <span>{{ item.message_count }} 条消息</span>
              </div>
            </div>
            <el-empty v-if="!sessions.length" description="暂无会话" :image-size="80" />
          </div>
          <template #footer>
            <el-button class="w-full" plain :icon="Delete" @click="handleClearAll">清空对话</el-button>
          </template>
        </el-card>
      </el-col>

      <!-- 右侧：对话区域 70% -->
      <el-col :xs="24" :sm="24" :md="17" :lg="17" :xl="17" class="h-full">
        <el-card class="ai-chat-card h-full" shadow="never">
          <!-- 顶部：当前对话标题 + 清空消息 -->
          <template #header>
            <div class="flex flex-items-center flex-justify-between">
              <span class="ai-card-title">{{ activeTitle }}</span>
              <el-button text type="danger" :icon="Delete" :disabled="!messages.length" @click="handleClearMessages">清空消息</el-button>
            </div>
          </template>

          <!-- 中间：消息列表 -->
          <div ref="messageListRef" class="ai-message-list">
            <div v-for="msg in messages" :key="msg.id" class="ai-message-row" :class="msg.role">
              <!-- 用户消息：右对齐蓝色气泡 -->
              <div v-if="msg.role === 'user'" class="ai-bubble ai-bubble-user">
                {{ msg.content }}
              </div>

              <!-- AI 消息：左对齐灰色气泡 -->
              <div v-else class="ai-bubble ai-bubble-assistant">
                <!-- 回答文本 -->
                <div class="ai-bubble-content">{{ msg.content }}</div>

                <!-- 引用来源：折叠面板 -->
                <el-collapse v-if="msg.sources && msg.sources.length" class="ai-source-collapse">
                  <el-collapse-item :title="`引用来源 (${msg.sources.length})`" name="source">
                    <div v-for="(src, idx) in msg.sources" :key="idx" class="ai-source-item">
                      <div class="ai-source-head">
                        <el-tag size="small" type="info">{{ src.doc_name }}</el-tag>
                        <span class="ai-source-clause">{{ src.clause }}</span>
                        <span class="ai-source-page">第 {{ src.page }} 页</span>
                      </div>
                      <div class="ai-source-snippet">{{ src.snippet }}</div>
                    </div>
                  </el-collapse-item>
                </el-collapse>

                <!-- 待确认动作 -->
                <el-card v-if="msg.pending_action && !confirmedMap[msg.id]" class="ai-pending-card" shadow="never">
                  <template #header>
                    <div class="flex flex-items-center gap-8px">
                      <el-icon color="var(--el-color-warning)"><Warning /></el-icon>
                      <span class="font-600">{{ msg.pending_action.action_label }}</span>
                    </div>
                  </template>
                  <div class="ai-pending-summary">{{ msg.pending_action.summary }}</div>
                  <div class="ai-pending-fields">
                    <div v-for="f in msg.pending_action.fields" :key="f.key" class="ai-pending-field">
                      <span class="ai-pending-label">{{ f.label }}：</span>
                      <span class="ai-pending-value">{{ f.value }}</span>
                    </div>
                  </div>
                  <div class="flex gap-8px m-t-12px">
                    <el-button type="primary" size="small" @click="handleConfirm(msg, true)">确认</el-button>
                    <el-button size="small" @click="handleConfirm(msg, false)">取消</el-button>
                  </div>
                </el-card>

                <!-- 反馈入口 -->
                <div v-if="!pendingSet.has(msg.id)" class="ai-feedback">
                  <el-tooltip content="点赞" placement="top">
                    <el-icon
                      class="ai-feedback-icon"
                      :class="{ 'is-active': msg.feedback === 'like' }"
                      @click="handleFeedback(msg, 'like')"
                    >
                      <component :is="msg.feedback === 'like' ? StarFilled : Star" />
                    </el-icon>
                  </el-tooltip>
                  <el-tooltip content="点踩" placement="top">
                    <el-icon
                      class="ai-feedback-icon"
                      :class="{ 'is-active': msg.feedback === 'dislike' }"
                      @click="handleFeedback(msg, 'dislike')"
                    >
                      <component :is="msg.feedback === 'dislike' ? CircleCloseFilled : CircleClose" />
                    </el-icon>
                  </el-tooltip>
                </div>
              </div>
            </div>

            <!-- AI 正在思考加载动画 -->
            <div v-if="loading" class="ai-message-row assistant">
              <div class="ai-bubble ai-bubble-assistant">
                <div class="ai-thinking">
                  <span class="ai-thinking-dot"></span>
                  <span class="ai-thinking-dot"></span>
                  <span class="ai-thinking-dot"></span>
                  AI 正在思考...
                </div>
              </div>
            </div>

            <el-empty v-if="!messages.length && !loading" description="开始和 AI 办事顾问对话吧" :image-size="100" />
          </div>

          <!-- 底部：输入区域 -->
          <div class="ai-input-area">
            <!-- 快捷问题标签 -->
            <div class="ai-quick-tags">
              <span
                v-for="(q, idx) in quickQuestions"
                :key="idx"
                class="ai-quick-tag"
                @click="handleQuickQuestion(q)"
              >{{ q }}</span>
            </div>
            <div class="flex gap-8px">
              <el-input
                v-model="inputText"
                type="textarea"
                :rows="2"
                resize="none"
                placeholder="请输入您的问题，例如：宿舍几点熄灯？"
                @keydown.enter.prevent="handleSend"
              />
              <el-button type="primary" :icon="Promotion" :loading="loading" :disabled="!inputText.trim()" @click="handleSend">发送</el-button>
            </div>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <!-- 点踩原因对话框 -->
    <el-dialog v-model="feedbackDialog.visible" title="反馈原因" width="420px">
      <el-input v-model="feedbackDialog.reason" type="textarea" :rows="4" placeholder="请告诉我们哪里做得不好，我们会努力改进" />
      <template #footer>
        <el-button @click="feedbackDialog.visible = false">取消</el-button>
        <el-button type="primary" @click="handleFeedbackSubmit">提交</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed, nextTick, onMounted } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import {
  Plus, Delete, Warning, Promotion, Star, StarFilled, CircleClose, CircleCloseFilled
} from "@element-plus/icons-vue";
import {
  getChatSessionsApi, createChatSessionApi, getChatSessionDetailApi,
  deleteChatSessionApi, clearChatSessionsApi, sendChatMessageApi,
  sendFeedbackApi, confirmActionApi,
  type ChatSession, type ChatMessage
} from "@/api/ai.ts";

/** 会话列表 */
const sessions = ref<ChatSession[]>([]);
/** 当前会话 ID */
const activeSessionId = ref<string>("");
/** 消息列表 */
const messages = ref<ChatMessage[]>([]);
/** 输入文本 */
const inputText = ref<string>("");
/** 加载状态 */
const loading = ref<boolean>(false);
/** 消息列表引用 */
const messageListRef = ref<HTMLElement>();
/** 已确认消息映射 */
const confirmedMap = reactive<Record<string, boolean>>({});
/** 待确认消息集合（含已确认/取消的不再展示反馈） */
const pendingSet = ref<Set<string>>(new Set());
/** 当前流式控制器 */
let abortController: AbortController | null = null;
/** 当前 SSE 累积内容 */
let streamingContent = "";

/** 快捷问题 */
const quickQuestions = [
  "宿舍几点熄灯？", "我要报修", "明天有课吗？", "如何请假？", "奖学金申请条件", "补办学生证"
];

/** 当前对话标题 */
const activeTitle = computed(() => {
  const s = sessions.value.find((i) => i.id === activeSessionId.value);
  return s ? s.title : "新对话";
});

/** 格式化时间 */
const formatTime = (t: string): string => {
  if (!t) return "";
  const d = new Date(t);
  const now = new Date();
  const diff = now.getTime() - d.getTime();
  if (diff < 60000) return "刚刚";
  if (diff < 3600000) return `${Math.floor(diff / 60000)} 分钟前`;
  if (diff < 86400000) return `${Math.floor(diff / 3600000)} 小时前`;
  return `${d.getMonth() + 1}-${d.getDate()}`;
};

/** 滚动到底部 */
const scrollToBottom = () => {
  nextTick(() => {
    if (messageListRef.value) {
      messageListRef.value.scrollTop = messageListRef.value.scrollHeight;
    }
  });
};

/** 加载会话列表 */
const loadSessions = async () => {
  try {
    // const res = await getChatSessionsApi();
    // sessions.value = res.list;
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
const handleNewSession = async () => {
  try {
    // const s = await createChatSessionApi();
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
const handleSwitchSession = async (id: string) => {
  if (id === activeSessionId.value) return;
  activeSessionId.value = id;
  try {
    // const res = await getChatSessionDetailApi(id);
    // messages.value = res.messages;
    // 模拟数据
    if (id === "s1") {
      messages.value = [
        { id: "m1", role: "user", content: "宿舍几点熄灯？", created_at: "" },
        {
          id: "m2", role: "assistant", content: "根据《学生宿舍管理规定》，宿舍熄灯时间为晚上 23:00。周末和节假日延长至 23:30。如因学习需要延长，可向宿管申请。",
          sources: [
            { doc_id: "d1", doc_name: "学生宿舍管理规定", clause: "第十二条", page: 8, snippet: "宿舍熄灯时间为晚上 23:00，周末及法定节假日可延长至 23:30。" }
          ],
          feedback: null, created_at: ""
        }
      ];
    } else if (id === "s2") {
      messages.value = [
        { id: "m3", role: "user", content: "如何请假？", created_at: "" },
        {
          id: "m4", role: "assistant", content: "请假需填写请假申请单，经辅导员审批。病假需附医院证明，事假需说明具体原因。3 天以内辅导员审批，3 天以上需学院审批。",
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
          feedback: null, created_at: ""
        }
      ];
      pendingSet.value.add("m4");
    } else {
      messages.value = [];
    }
    scrollToBottom();
  } catch (e) {
    ElMessage.error("加载会话失败");
  }
};

/** 清空所有会话 */
const handleClearAll = async () => {
  try {
    await ElMessageBox.confirm("确定清空所有会话吗？此操作不可恢复", "提示", { type: "warning" });
    // await clearChatSessionsApi();
    sessions.value = [];
    activeSessionId.value = "";
    messages.value = [];
    ElMessage.success("已清空所有会话");
  } catch (e) {
    /* 取消 */
  }
};

/** 清空当前会话消息 */
const handleClearMessages = async () => {
  try {
    await ElMessageBox.confirm("确定清空当前对话消息吗？", "提示", { type: "warning" });
    // await deleteChatSessionApi(activeSessionId.value);
    messages.value = [];
    ElMessage.success("已清空消息");
  } catch (e) {
    /* 取消 */
  }
};

/** 发送消息 */
const handleSend = async () => {
  const text = inputText.value.trim();
  if (!text || loading.value) return;

  // 确保 activeSessionId 存在
  if (!activeSessionId.value) {
    await handleNewSession();
  }

  // 追加用户消息
  const userMsg: ChatMessage = {
    id: `m${Date.now()}`,
    role: "user",
    content: text,
    created_at: new Date().toISOString()
  };
  messages.value.push(userMsg);
  inputText.value = "";
  loading.value = true;
  scrollToBottom();

  // 追加 AI 占位消息（流式更新）
  const aiMsg: ChatMessage = {
    id: `m${Date.now() + 1}`,
    role: "assistant",
    content: "",
    feedback: null,
    created_at: new Date().toISOString()
  };
  messages.value.push(aiMsg);
  streamingContent = "";

  try {
    // 真实 API 调用：SSE 流式接收
    // abortController = sendChatMessageApi(
    //   { session_id: activeSessionId.value, content: text },
    //   (chunk) => {
    //     streamingContent += chunk;
    //     aiMsg.content = streamingContent;
    //     scrollToBottom();
    //   },
    //   (finalMsg) => {
    //     Object.assign(aiMsg, finalMsg);
    //     loading.value = false;
    //     if (finalMsg.pending_action) pendingSet.value.add(aiMsg.id);
    //     scrollToBottom();
    //   },
    //   (err) => {
    //     loading.value = false;
    //     aiMsg.content = `请求失败：${err.message}`;
    //   }
    // );

    // 模拟流式回复
    const mockReply = getMockReply(text);
    let i = 0;
    const timer = setInterval(() => {
      if (i < mockReply.length) {
        streamingContent += mockReply[i];
        aiMsg.content = streamingContent;
        i++;
        scrollToBottom();
      } else {
        clearInterval(timer);
        loading.value = false;
        // 模拟带待确认动作
        if (text.includes("请假")) {
          aiMsg.pending_action = {
            action_type: "leave_apply",
            action_label: "是否为您发起请假申请？",
            summary: "已为您提取以下请假信息，请确认后提交申请。",
            fields: [
              { key: "type", label: "请假类型", value: "事假" },
              { key: "days", label: "请假天数", value: "1 天" },
              { key: "reason", label: "请假原因", value: text }
            ]
          };
          pendingSet.value.add(aiMsg.id);
        }
        scrollToBottom();
      }
    }, 30);
  } catch (e) {
    loading.value = false;
    aiMsg.content = "请求失败，请重试";
  }
};

/** 模拟回复 */
const getMockReply = (q: string): string => {
  if (q.includes("熄灯")) return "根据《学生宿舍管理规定》，宿舍熄灯时间为晚上 23:00。周末和节假日延长至 23:30。";
  if (q.includes("报修")) return "请前往事务申请页面提交报修单，需填写报修物品、故障描述和联系方式，后勤将在 24 小时内处理。";
  if (q.includes("有课")) return "请查看课程表页面，今日共有 3 节课：高等数学(8:00)、英语(10:00)、程序设计(14:00)。";
  if (q.includes("请假")) return "请假需填写申请单，3 天以内辅导员审批，3 天以上需学院审批。我可以为您发起请假申请。";
  if (q.includes("奖学金")) return "奖学金申请条件：1. 综合素质测评排名前 30%；2. 无挂科记录；3. 无违纪处分。";
  return `关于"${q}"的问题，建议您查看相关制度文件或前往办事大厅办理。如需进一步帮助，请详细描述您的需求。`;
};

/** 快捷问题点击 */
const handleQuickQuestion = (q: string) => {
  inputText.value = q;
  handleSend();
};

/** 反馈对话框 */
const feedbackDialog = reactive<{ visible: boolean; reason: string; msg: ChatMessage | null }>({
  visible: false, reason: "", msg: null
});

/** 点击反馈 */
const handleFeedback = (msg: ChatMessage, type: "like" | "dislike") => {
  if (type === "dislike") {
    feedbackDialog.msg = msg;
    feedbackDialog.reason = "";
    feedbackDialog.visible = true;
    return;
  }
  msg.feedback = "like";
  // sendFeedbackApi({ message_id: msg.id, feedback: "like" });
  ElMessage.success("感谢您的反馈");
};

/** 提交点踩反馈 */
const handleFeedbackSubmit = async () => {
  if (!feedbackDialog.msg) return;
  feedbackDialog.msg.feedback = "dislike";
  feedbackDialog.msg.feedback_reason = feedbackDialog.reason;
  // await sendFeedbackApi({ message_id: feedbackDialog.msg.id, feedback: "dislike", reason: feedbackDialog.reason });
  feedbackDialog.visible = false;
  ElMessage.success("感谢您的反馈");
};

/** 确认/取消待确认动作 */
const handleConfirm = async (msg: ChatMessage, confirmed: boolean) => {
  confirmedMap[msg.id] = true;
  // await confirmActionApi({ message_id: msg.id, confirmed });
  if (confirmed) {
    ElMessage.success("已为您提交申请，可在我的申请中查看进度");
  } else {
    ElMessage.info("已取消");
  }
};

onMounted(() => {
  loadSessions();
});
</script>

<style lang="scss" scoped>
.ai-page {
  height: calc(100vh - 56px);
}

.ai-card-title {
  font-size: 15px;
  font-weight: 600;
  color: var(--el-text-color-primary);
}

.ai-session-card :deep(.el-card__body),
.ai-chat-card :deep(.el-card__body) {
  display: flex;
  flex-direction: column;
  flex: 1;
  overflow: hidden;
}

/* 会话列表 */
.ai-session-list {
  flex: 1;
  overflow-y: auto;
  margin: -8px 0;
}

.ai-session-item {
  padding: 10px 12px;
  border-radius: 8px;
  cursor: pointer;
  margin-bottom: 4px;
  transition: background 0.2s;
  &:hover {
    background: var(--el-fill-color-light);
  }
  &.is-active {
    background: var(--el-color-primary-light-9);
    .ai-session-title {
      color: var(--el-color-primary);
      font-weight: 600;
    }
  }
}

.ai-session-title {
  font-size: 14px;
  color: var(--el-text-color-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.ai-session-meta {
  display: flex;
  justify-content: space-between;
  font-size: 12px;
  color: var(--el-text-color-secondary);
  margin-top: 4px;
}

/* 消息列表 */
.ai-message-list {
  flex: 1;
  overflow-y: auto;
  padding: 12px 0;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.ai-message-row {
  display: flex;
  &.user {
    justify-content: flex-end;
  }
  &.assistant {
    justify-content: flex-start;
  }
}

.ai-bubble {
  max-width: 75%;
  padding: 10px 14px;
  border-radius: 12px;
  font-size: 14px;
  line-height: 1.6;
  word-break: break-word;
}

.ai-bubble-user {
  background: var(--el-color-primary);
  color: #fff;
  border-bottom-right-radius: 4px;
}

.ai-bubble-assistant {
  background: var(--el-fill-color-light);
  color: var(--el-text-color-primary);
  border-bottom-left-radius: 4px;
}

.ai-bubble-content {
  white-space: pre-wrap;
}

/* 引用来源 */
.ai-source-collapse {
  border: none;
  margin-top: 8px;
  :deep(.el-collapse-item__header) {
    font-size: 12px;
    color: var(--el-text-color-secondary);
    background: transparent;
    border: none;
    height: 28px;
    line-height: 28px;
  }
  :deep(.el-collapse-item__wrap) {
    background: transparent;
    border: none;
  }
}

.ai-source-item {
  padding: 6px 0;
  border-top: 1px dashed var(--el-border-color-lighter);
  &:first-child {
    border-top: none;
  }
}

.ai-source-head {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 4px;
}

.ai-source-clause,
.ai-source-page {
  font-size: 12px;
  color: var(--el-text-color-secondary);
}

.ai-source-snippet {
  font-size: 12px;
  color: var(--el-text-color-regular);
  background: var(--el-fill-color);
  padding: 6px 8px;
  border-radius: 4px;
  line-height: 1.5;
}

/* 待确认动作 */
.ai-pending-card {
  margin-top: 8px;
  border: 1px solid var(--el-color-warning-light-5);
  :deep(.el-card__header) {
    padding: 8px 12px;
  }
  :deep(.el-card__body) {
    padding: 12px;
  }
}

.ai-pending-summary {
  font-size: 13px;
  color: var(--el-text-color-regular);
  margin-bottom: 8px;
}

.ai-pending-fields {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.ai-pending-field {
  font-size: 13px;
  display: flex;
}

.ai-pending-label {
  color: var(--el-text-color-secondary);
  flex-shrink: 0;
}

.ai-pending-value {
  color: var(--el-text-color-primary);
  font-weight: 500;
}

/* 反馈 */
.ai-feedback {
  display: flex;
  gap: 12px;
  margin-top: 8px;
}

.ai-feedback-icon {
  font-size: 16px;
  color: var(--el-text-color-secondary);
  cursor: pointer;
  transition: color 0.2s;
  &:hover {
    color: var(--el-color-primary);
  }
  &.is-active {
    color: var(--el-color-primary);
  }
}

/* 思考动画 */
.ai-thinking {
  display: flex;
  align-items: center;
  gap: 6px;
  color: var(--el-text-color-secondary);
  font-size: 13px;
}

.ai-thinking-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--el-color-primary);
  animation: ai-thinking-bounce 1.2s infinite ease-in-out;
  &:nth-child(2) {
    animation-delay: 0.2s;
  }
  &:nth-child(3) {
    animation-delay: 0.4s;
  }
}

@keyframes ai-thinking-bounce {
  0%, 80%, 100% {
    transform: scale(0.6);
    opacity: 0.5;
  }
  40% {
    transform: scale(1);
    opacity: 1;
  }
}

/* 输入区域 */
.ai-input-area {
  border-top: 1px solid var(--el-border-color-lighter);
  padding-top: 12px;
}

.ai-quick-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-bottom: 8px;
}

.ai-quick-tag {
  font-size: 12px;
  color: var(--el-text-color-regular);
  padding: 4px 10px;
  background: var(--el-fill-color-light);
  border-radius: 12px;
  cursor: pointer;
  transition: all 0.2s;
  &:hover {
    color: var(--el-color-primary);
    background: var(--el-color-primary-light-9);
  }
}
</style>