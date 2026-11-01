<template>
  <el-card class="portal-card" shadow="never">
    <template #header>
      <div class="flex flex-items-center flex-justify-between">
        <span class="portal-card-title">{{ $t("menu.portal.noticeTitle") }}</span>
        <el-link type="primary" :underline="false" @click="handleFeature">{{ $t("menu.portal.noticeMore") }} →</el-link>
      </div>
    </template>
    <div v-for="(item, idx) in noticeList" :key="idx" class="portal-notice">
      <div class="flex-1 overflow-hidden">
        <div class="portal-notice-name">{{ item.title }}</div>
        <div class="portal-notice-meta">{{ item.dept }} · {{ item.date }} · {{ item.read }} 次阅读</div>
      </div>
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

const noticeList = computed(() => tm("menu.portal.noticeList") as any[]);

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
.portal-notice {
  display: flex;
  align-items: center;
  padding: 9px 0;
  border-bottom: 1px dashed var(--el-border-color-lighter);
  &:last-child {
    border-bottom: none;
  }
}
.portal-notice-name {
  font-size: 14px;
  color: var(--el-text-color-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.portal-notice-meta {
  font-size: 12px;
  color: var(--el-text-color-secondary);
  margin-top: 2px;
}
</style>