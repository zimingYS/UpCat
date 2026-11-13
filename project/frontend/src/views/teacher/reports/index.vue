<template>
  <!-- AI 分析报告（教师端）：与管理端共用 ReportsWorkbench，接口与聚合口径收窄到本人指导的学生 -->
  <ReportsWorkbench mode="teacher" />
</template>

<script setup lang="ts">
import ReportsWorkbench from "@/components/reports/ReportsWorkbench.vue";
</script>
