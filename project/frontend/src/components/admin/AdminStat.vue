<script setup lang="ts">
/**
 * 页头卡内的单个统计项：大数字 + 小标签。
 * tone 决定数字语义色（成功 / 警告 / 危险 / 次要 / 主色）。
 */
withDefaults(
  defineProps<{
    value: string | number;
    label: string;
    tone?: "ok" | "warn" | "danger" | "muted" | "primary";
  }>(),
  { tone: undefined },
);
</script>

<template>
  <div class="admin-stat">
    <b :class="tone ? `is-${tone}` : undefined">{{ value }}</b>
    <small>{{ label }}</small>
  </div>
</template>
