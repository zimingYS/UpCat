<template>
  <div ref="messageListRef" class="ai-message-list">
    <div v-for="msg in messages" :key="msg.id" class="ai-message-row" :class="msg.role">
      <!-- 用户消息：右对齐蓝色气泡 -->
      <div v-if="msg.role === 'user'" class="ai-bubble ai-bubble-user">
        {{ msg.content }}
      </div>

      <!-- AI 消息：左对齐灰色气泡 -->
      <div v-else class="ai-bubble ai-bubble-assistant">
        <div class="ai-bubble-content">{{ msg.content }}</div>

        <!-- 引用来源 -->
        <el-collapse v-if="msg.sources && msg.sources.length" class="ai-source-collapse">
          <el-collapse-item :title="$t('views.ai.msg.sources', { count: msg.sources.length })" name="source">
            <div v-for="(src, idx) in msg.sources" :key="idx" class="ai-source-item">
              <div class="ai-source-head">
                <el-tag size="small" type="info">{{ src.doc_name }}</el-tag>
                <span class="ai-source-clause">{{ src.clause }}</span>
                <span class="ai-source-page">{{ $t('views.ai.msg.page', { page: src.page }) }}</span>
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
            <el-button type="primary" size="small" @click="emit('confirmAction', msg, true)">{{ $t('common.btn.confirm') }}</el-button>
            <el-button size="small" @click="emit('confirmAction', msg, false)">{{ $t('common.btn.cancel') }}</el-button>
          </div>
        </el-card>

        <!-- 反馈入口 -->
        <div v-if="!pendingSet.has(msg.id)" class="ai-feedback">
          <el-tooltip :content="$t('views.ai.msg.like')" placement="top">
            <el-icon
              class="ai-feedback-icon"
              :class="{ 'is-active': msg.feedback === 'like' }"
              @click="emit('feedback', msg, 'like')"
            >
              <component :is="msg.feedback === 'like' ? StarFilled : Star" />
            </el-icon>
          </el-tooltip>
          <el-tooltip :content="$t('views.ai.msg.dislike')" placement="top">
            <el-icon
              class="ai-feedback-icon"
              :class="{ 'is-active': msg.feedback === 'dislike' }"
              @click="emit('feedback', msg, 'dislike')"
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
          {{ $t('views.ai.msg.thinking') }}
        </div>
      </div>
    </div>

    <el-empty v-if="!messages.length && !loading" :description="$t('views.ai.msg.welcome')" :image-size="100" />
  </div>
</template>

<script setup lang="ts">
import { ref, watch, nextTick } from "vue";
import { Warning, Star, StarFilled, CircleClose, CircleCloseFilled } from "@element-plus/icons-vue";
import { type ChatMessage } from "@/api/ai.ts";

const props = defineProps<{
  messages: ChatMessage[];
  loading: boolean;
  confirmedMap: Record<string, boolean>;
  pendingSet: Set<string>;
}>();

const emit = defineEmits<{
  (e: "confirmAction", msg: ChatMessage, confirmed: boolean): void;
  (e: "feedback", msg: ChatMessage, type: "like" | "dislike"): void;
}>();

const messageListRef = ref<HTMLElement>();

/** 滚动到底部 */
const scrollToBottom = () => {
  nextTick(() => {
    if (messageListRef.value) {
      messageListRef.value.scrollTop = messageListRef.value.scrollHeight;
    }
  });
};

// 消息列表整体替换（如切换会话）时自动滚动
watch(() => props.messages, scrollToBottom);

defineExpose({ scrollToBottom });
</script>

<style lang="scss" scoped>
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
</style>