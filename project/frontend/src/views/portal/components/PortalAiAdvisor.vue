<template>
  <el-card class="portal-card portal-ai" shadow="never">
    <template #header><span class="portal-card-title">{{ $t("menu.portal.aiTitle") }}</span></template>
    <el-input
      :placeholder="$t('menu.portal.aiPlaceholder')"
      :prefix-icon="ChatDotRound"
      class="m-b-12px"
      @click="handleFeature"
    />
    <div class="portal-ai-hot">
      <span v-for="(q, idx) in aiHot" :key="idx" class="portal-ai-tag" @click="handleFeature">{{ q }}</span>
    </div>
  </el-card>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { useRouter } from "vue-router";
import { useI18n } from "vue-i18n";
import { ChatDotRound } from "@element-plus/icons-vue";
import useUserStore from "@/stores/modules/user.ts";
import { LOGIN_URL, HOME_URL } from "@/config/index.ts";

const userStore = useUserStore();
const router = useRouter();
const { tm } = useI18n();

const aiHot = computed(() => tm("menu.portal.aiHot") as any[]);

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
.portal-ai :deep(.el-input__inner) {
  cursor: pointer;
}
.portal-ai-hot {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.portal-ai-tag {
  font-size: 13px;
  color: var(--el-text-color-regular);
  padding: 6px 10px;
  background: var(--el-fill-color-light);
  border-radius: 6px;
  cursor: pointer;
  &:hover {
    color: var(--el-color-primary);
    background: var(--el-color-primary-light-9);
  }
}
</style>