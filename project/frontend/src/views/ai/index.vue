<template>
  <div class="p-16px ai-page">
    <el-row :gutter="16" class="h-full">
      <!-- 左侧：会话列表 30% -->
      <el-col :xs="24" :sm="24" :md="7" :lg="7" :xl="7" class="h-full">
        <SessionList
          :sessions="sessions"
          :active-session-id="activeSessionId"
          @select="switchSession"
          @create="createSession"
          @clear="clearAllSessions"
        />
      </el-col>

      <!-- 右侧：对话区域 70% -->
      <el-col :xs="24" :sm="24" :md="17" :lg="17" :xl="17" class="h-full">
        <el-card class="ai-chat-card h-full" shadow="never">
          <template #header>
            <div class="flex flex-items-center flex-justify-between">
              <span class="ai-card-title">{{ activeTitle }}</span>
              <el-button text type="danger" :icon="Delete" :disabled="!messages.length" @click="clearMessages">{{ $t('views.ai.btn.clear') }}</el-button>
            </div>
          </template>

          <ChatMessageList
            ref="messageListRef"
            :messages="messages"
            :loading="loading"
            :confirmed-map="confirmedMap"
            :pending-set="pendingSet"
            @confirm-action="confirmAction"
            @feedback="handleFeedback"
          />

          <ChatInput :loading="loading" @send="handleSend" />
        </el-card>
      </el-col>
    </el-row>

    <!-- 点踩原因对话框 -->
    <el-dialog v-model="feedbackDialog.visible" :title="$t('views.ai.dialog.feedback')" width="420px">
      <el-input v-model="feedbackDialog.reason" type="textarea" :rows="4" :placeholder="$t('views.ai.placeholder.feedback')" />
      <template #footer>
        <el-button @click="feedbackDialog.visible = false">{{ $t('common.btn.cancel') }}</el-button>
        <el-button type="primary" @click="handleFeedbackSubmit">{{ $t('views.ai.btn.submit') }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { Delete } from "@element-plus/icons-vue";
import SessionList from "./components/SessionList.vue";
import ChatMessageList from "./components/ChatMessageList.vue";
import ChatInput from "./components/ChatInput.vue";
import { useChatSession } from "./composables/useChatSession";
import { useSseStream } from "./composables/useSseStream";

const {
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
} = useChatSession();

const { loading, sendMessage } = useSseStream();

const messageListRef = ref<InstanceType<typeof ChatMessageList>>();

const scrollToBottom = () => messageListRef.value?.scrollToBottom();

const handleSend = (text: string) => {
  sendMessage(text, {
    messages,
    pendingSet,
    activeSessionId,
    ensureSession: createSession,
    onScroll: scrollToBottom
  });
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

.ai-chat-card :deep(.el-card__body) {
  display: flex;
  flex-direction: column;
  flex: 1;
  overflow: hidden;
}
</style>