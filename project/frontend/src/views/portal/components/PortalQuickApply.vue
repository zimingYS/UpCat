<template>
  <el-card class="portal-card" shadow="never">
    <template #header><span class="portal-card-title">{{ $t("menu.portal.quickTitle") }}</span></template>
    <div
      v-for="(item, idx) in quickApply"
      :key="idx"
      class="portal-line"
      @click="handleFeature"
    >
      <span class="portal-line-title">{{ item.title }}</span>
      <span class="portal-line-desc">{{ item.dept }} · {{ item.count }} 人已办</span>
    </div>
  </el-card>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { useRouter } from "vue-router";
import { useI18n } from "vue-i18n";
import useUserStore from "@/stores/modules/user.ts";
import { LOGIN_URL, HOME_URL } from "@/config/index.ts";

const userStore = useUserStore();
const router = useRouter();
const { tm } = useI18n();

const quickApply = computed(() => tm("menu.portal.quickApply") as any[]);

const handleFeature = () => {
  if (userStore.token) {
    router.push(HOME_URL);
  } else {
    router.push(LOGIN_URL);
  }
};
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
  cursor: pointer;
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