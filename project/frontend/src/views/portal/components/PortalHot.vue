<template>
  <el-card class="portal-card" shadow="never">
    <template #header><span class="portal-card-title">{{ $t("menu.portal.hotTitle") }}</span></template>
    <div v-for="(item, idx) in hotList" :key="idx" class="portal-line">
      <span class="portal-line-title">{{ item.name }}</span>
      <span class="portal-line-desc">{{ item.cycle }}</span>
    </div>
  </el-card>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";

const { tm } = useI18n();

const hotList = computed(() => tm("menu.portal.hotList") as any[]);
</script>

<style lang="scss" scoped>
.portal-card {
  border-radius: 10px;
  margin-bottom: 0;
}
.portal-card-title {
  font-size: 15px;
  font-weight: 600;
  color: var(--el-text-color-primary);
}
.portal-line {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 9px 0;
  border-bottom: 1px dashed var(--el-border-color-lighter);
  &:last-child {
    border-bottom: none;
  }
  &:hover .portal-line-title {
    color: var(--el-color-primary);
  }
}
.portal-line-title {
  font-size: 14px;
  color: var(--el-text-color-primary);
}
.portal-line-desc {
  font-size: 12px;
  color: var(--el-text-color-secondary);
}
</style>