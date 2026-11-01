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
        placeholder="请输入您的问题，例如：宿舍几点熄灯？"
        @keydown.enter.prevent="handleSend"
      />
      <el-button type="primary" :icon="Promotion" :loading="loading" :disabled="!inputText.trim()" @click="handleSend">发送</el-button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from "vue";
import { Promotion } from "@element-plus/icons-vue";

defineProps<{
  loading: boolean;
}>();

const emit = defineEmits<{
  (e: "send", text: string): void;
}>();

/** 输入文本 */
const inputText = ref<string>("");

/** 快捷问题 */
const quickQuestions = [
  "宿舍几点熄灯？",
  "我要报修",
  "明天有课吗？",
  "如何请假？",
  "奖学金申请条件",
  "补办学生证"
];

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