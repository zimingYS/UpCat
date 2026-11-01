<template>
  <el-card class="portal-card" shadow="never">
    <template #header>
      <div class="flex flex-items-center flex-justify-between">
        <span class="portal-card-title">{{ $t("menu.portal.todoTitle") }}</span>
        <el-link type="primary" :underline="false" @click="handleFeature">{{ $t("menu.portal.todoMore") }} →</el-link>
      </div>
    </template>
    <div v-for="(item, idx) in todoList" :key="idx" class="portal-todo">
      <span class="portal-todo-title">{{ item.title }}</span>
      <el-tag size="small" :type="item.important ? 'danger' : 'warning'" effect="light">{{ item.tag }}</el-tag>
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

const todoList = computed(() => tm("menu.portal.todoList") as any[]);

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
.portal-todo {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 9px 0;
  border-bottom: 1px dashed var(--el-border-color-lighter);
  &:last-child {
    border-bottom: none;
  }
}
.portal-todo-title {
  font-size: 13px;
  color: var(--el-text-color-primary);
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>