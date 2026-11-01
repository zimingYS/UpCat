<template>
  <el-aside :width="isCollapse ? '64px' : '220px'" class="portal-aside">
    <el-menu
      :default-active="activeMenu"
      :collapse="isCollapse"
      :collapse-transition="false"
      class="portal-menu"
      @select="handleMenu"
    >
      <el-menu-item v-for="item in menu" :key="item.key" :index="item.key">
        <el-icon><component :is="iconMap[item.icon]" /></el-icon>
        <template #title>{{ item.label }}</template>
      </el-menu-item>
    </el-menu>
  </el-aside>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { useRouter } from "vue-router";
import { useI18n } from "vue-i18n";
import {
  HomeFilled, OfficeBuilding, EditPen, Document, ChatDotRound, Bell, Reading, Calendar, User
} from "@element-plus/icons-vue";
import useUserStore from "@/stores/modules/user.ts";
import { LOGIN_URL, HOME_URL } from "@/config/index.ts";

defineProps<{ isCollapse: boolean }>();

const userStore = useUserStore();
const router = useRouter();
const { tm } = useI18n();

const activeMenu = ref("workbench");

const iconMap: Record<string, any> = {
  HomeFilled, OfficeBuilding, EditPen, Document, ChatDotRound, Bell, Reading, Calendar, User
};

const menu = computed(() => tm("menu.portal.menu") as any[]);

const handleMenu = (_index: string) => {
  if (userStore.token) {
    router.push(HOME_URL);
  } else {
    router.push(LOGIN_URL);
  }
};
</script>

<style lang="scss" scoped>
.portal-aside {
  border-right: 1px solid var(--el-border-color-light);
  background: var(--el-bg-color);
  transition: width 0.2s;
  overflow: hidden;
}
.portal-menu {
  border-right: none;
  height: 100%;
}
</style>