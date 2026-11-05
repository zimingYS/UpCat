<template>
  <el-card class="ai-session-card h-full" shadow="never">
    <template #header>
      <div class="flex flex-items-center flex-justify-between">
        <span class="ai-card-title">{{ $t('views.ai.session.title') }}</span>
        <el-button type="primary" size="small" :icon="Plus" @click="emit('create')">{{ $t('views.ai.session.new') }}</el-button>
      </div>
    </template>
    <div class="ai-session-list">
      <div
        v-for="item in sessions"
        :key="item.id"
        class="ai-session-item"
        :class="{ 'is-active': item.id === activeSessionId }"
        @click="emit('select', item.id)"
      >
        <div class="ai-session-title">{{ item.title }}</div>
        <div class="ai-session-meta">
          <span>{{ formatTime(item.updated_at) }}</span>
          <span>{{ item.message_count }} {{ $t('views.ai.session.count') }}</span>
        </div>
      </div>
      <el-empty v-if="!sessions.length" :description="$t('views.ai.session.empty')" :image-size="80" />
    </div>
    <template #footer>
      <el-button class="w-full" plain :icon="Delete" @click="emit('clear')">{{ $t('views.ai.session.clear') }}</el-button>
    </template>
  </el-card>
</template>

<script setup lang="ts">
import { Plus, Delete } from "@element-plus/icons-vue";
import { type ChatSession } from "@/api/ai.ts";
import { formatTime } from "../composables/useChatSession";

defineProps<{
  sessions: ChatSession[];
  activeSessionId: string;
}>();

const emit = defineEmits<{
  (e: "select", id: string): void;
  (e: "create"): void;
  (e: "clear"): void;
}>();
</script>

<style lang="scss" scoped>
.ai-card-title {
  font-size: 15px;
  font-weight: 600;
  color: var(--el-text-color-primary);
}

.ai-session-card :deep(.el-card__body) {
  display: flex;
  flex-direction: column;
  flex: 1;
  overflow: hidden;
}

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
</style>