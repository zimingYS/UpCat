<template>
  <el-card shadow="never">
    <template #header><span class="font-600">{{ $t('views.apply.faq') }}</span></template>
    <el-collapse>
      <el-collapse-item v-for="f in items" :key="f.id" :title="f.question" :name="f.id">
        <div class="apply-faq-answer">{{ f.answer }}</div>
      </el-collapse-item>
    </el-collapse>
  </el-card>
</template>

<script setup lang="ts">
import type { ApplyFaq } from "@/api/apply.ts";

defineProps<{ items: ApplyFaq[] }>();
</script>

<style lang="scss" scoped>
.apply-faq-answer {
  font-size: 13px;
  color: var(--el-text-color-regular);
  line-height: 1.6;
}
</style>