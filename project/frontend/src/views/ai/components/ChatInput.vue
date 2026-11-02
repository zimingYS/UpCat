<template>
  <div class="ai-input-area">
    <!-- 快捷问题标签 -->
    <div class="ai-quick-tags">
      <span
        v-for="(q, idx) in quickQuestions"
        :key="idx"
        class="ai-quick-tag"
        @click="handleQuick(q)"
      >{{ q }}</span>
    </div>
    <div class="flex gap-8px">
      <el-input
        v-model="inputText"
        type="textarea"
        :rows="2"
        resize="none"
        :placeholder="t('menu.ai.placeholder')"
        @keydown.enter.prevent="handleSend"
      />
      <el-button type="primary" :icon="Promotion" :loading="loading" :disabled="!inputText.trim()" @click="handleSend">发送</el-button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { useI18n } from "vue-i18n";
import { Promotion } from "@element-plus/icons-vue";

defineProps<{
  loading: boolean;
}>();

const emit = defineEmits<{
  (e: "send", text: string): void;
}>();

const { t } = useI18n();

/** 输入文本 */
const inputText = ref<string>("");

/** 快捷问题（走 i18n，覆盖办事引导/规章问答/报修诊断/课表助手等 Agent 场景） */
const quickQuestions = computed<string[]>(() => t("menu.ai.quickQuestions") as unknown as string[]);

/** 发送消息 */
const handleSend = () => {
  const text = inputText.value.trim();
  if (!text) return;
  emit("send", text);
  inputText.value = "";
};

/** 快捷问题点击 */
const handleQuick = (q: string) => {
  inputText.value = q;
  handleSend();
};
</script>

<style lang="scss" scoped>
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