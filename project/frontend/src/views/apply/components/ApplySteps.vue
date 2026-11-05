<template>
  <el-card shadow="never" class="m-b-16px">
    <template #header><span class="font-600">{{ $t('views.apply.steps') }}</span></template>
    <el-timeline>
      <el-timeline-item
        v-for="node in nodes"
        :key="node.id"
        :type="timelineType(node.status)"
        :timestamp="node.time || ''"
        :hollow="node.status === 'pending'"
      >
        <div class="font-600">{{ node.title }}</div>
        <div class="text-12px text-[--el-text-color-secondary]">{{ node.description }}</div>
      </el-timeline-item>
    </el-timeline>
  </el-card>
</template>

<script setup lang="ts">
import type { ApplyTrackNode } from "@/api/apply.ts";

defineProps<{ nodes: ApplyTrackNode[] }>();

/** 时间线节点状态映射为 timeline-item 类型 */
const timelineType = (s: string): "primary" | "success" | "info" => {
  const map: Record<string, "primary" | "success" | "info"> = { done: "success", current: "primary", pending: "info" };
  return map[s] || "info";
};
</script>