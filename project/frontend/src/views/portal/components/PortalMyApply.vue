<template>
  <el-card class="portal-card" shadow="never">
    <template #header>
      <div class="flex flex-items-center flex-justify-between">
        <span class="portal-card-title">{{ $t("menu.portal.myApplyTitle") }}</span>
        <el-radio-group size="small" v-model="applyTab">
          <el-radio-button v-for="(tab, idx) in myApplyTabs" :key="idx" :label="idx">{{ tab }}</el-radio-button>
        </el-radio-group>
      </div>
    </template>
    <div v-for="(item, idx) in filteredApply" :key="idx" class="portal-apply">
      <div class="flex-1 overflow-hidden">
        <div class="portal-apply-name">{{ item.name }}</div>
        <div class="portal-apply-step">{{ item.step }} · {{ item.time }}</div>
      </div>
      <el-tag size="small" :type="item.statusType" effect="light">{{ item.status }}</el-tag>
    </div>
  </el-card>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { useI18n } from "vue-i18n";

const { tm } = useI18n();

const applyTab = ref(0);
const myApplyTabs = computed(() => tm("menu.portal.myApplyTabs") as any[]);
const myApplyList = computed(() => tm("menu.portal.myApplyList") as any[]);

/** 申请列表按 tab 过滤：0全部 1审批中 2已通过 3已驳回 */
const filteredApply = computed(() => {
  if (applyTab.value === 0) return myApplyList.value;
  const typeMap: Record<number, string> = { 1: "warning", 2: "success", 3: "danger" };
  return myApplyList.value.filter((i: any) => i.statusType === typeMap[applyTab.value]);
});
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
.portal-apply {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 9px 0;
  border-bottom: 1px dashed var(--el-border-color-lighter);
  &:last-child {
    border-bottom: none;
  }
}
.portal-apply-name {
  font-size: 14px;
  color: var(--el-text-color-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.portal-apply-step {
  font-size: 12px;
  color: var(--el-text-color-secondary);
  margin-top: 2px;
}
</style>