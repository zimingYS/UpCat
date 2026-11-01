<template>
  <el-container class="koi-admin-layout">
    <!-- Header -->
    <el-header class="koi-admin-header">
      <div class="flex flex-items-center h-100% gap-12px">
        <el-image class="rounded-full w-32px h-32px" :src="logo" />
        <span class="font-600 text-lg text-[--el-text-color-primary]">{{ $t("menu.admin.title") }}</span>
        <el-divider direction="vertical" class="m-x-4px" />
        <!-- 面包屑 -->
        <el-breadcrumb separator="/" class="<md:hidden">
          <el-breadcrumb-item :to="{ path: '/admin/dashboard' }">{{ $t("menu.admin.title") }}</el-breadcrumb-item>
          <el-breadcrumb-item>{{ currentTitle }}</el-breadcrumb-item>
        </el-breadcrumb>
      </div>
      <div class="flex flex-items-center gap-8px">
        <KoiDark></KoiDark>
        <KoiLanguage></KoiLanguage>
        <el-divider direction="vertical" class="m-x-4px" />
        <el-dropdown @command="handleUserCommand">
          <div class="flex flex-items-center gap-6px cursor-pointer">
            <el-avatar :size="28" :src="avatar" />
            <span class="text-14px text-[--el-text-color-primary]">{{ userStore.loginName || "admin" }}</span>
          </div>
          <template #dropdown>
            <el-dropdown-menu>
              <el-dropdown-item command="logout">{{ $t("button.logout") }}</el-dropdown-item>
            </el-dropdown-menu>
          </template>
        </el-dropdown>
      </div>
    </el-header>

    <el-container class="koi-admin-body">
      <!-- Aside -->
      <el-aside :width="globalStore.isCollapse ? '64px' : '220px'" class="koi-admin-aside">
        <el-scrollbar>
          <el-menu
            :default-active="activeMenu"
            :collapse="globalStore.isCollapse"
            :collapse-transition="false"
            class="koi-admin-menu"
            router
          >
            <el-menu-item v-for="item in menuList" :key="item.path" :index="item.path">
              <el-icon><component :is="item.icon" /></el-icon>
              <template #title>{{ $t(item.title) }}</template>
            </el-menu-item>
          </el-menu>
        </el-scrollbar>
      </el-aside>

      <!-- Main -->
      <el-main class="koi-admin-main">
        <router-view v-slot="{ Component }">
          <transition :name="globalStore.transition" mode="out-in">
            <component :is="Component" />
          </transition>
        </router-view>
      </el-main>
    </el-container>
  </el-container>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { useRouter, useRoute } from "vue-router";
import { useI18n } from "vue-i18n";
import {
  HomeFilled, Document, Reading, Tools, Management, Bell, Setting, DataAnalysis
} from "@element-plus/icons-vue";
import useGlobalStore from "@/stores/modules/global.ts";
import useUserStore from "@/stores/modules/user.ts";
import { LOGIN_URL } from "@/config/index.ts";
import logo from "@/assets/images/logo/logo.webp";
import avatar from "@/assets/images/logo/logo.webp";
import KoiDark from "@/layouts/components/Header/components/Dark.vue";
import KoiLanguage from "@/layouts/components/Header/components/Language.vue";

const globalStore = useGlobalStore();
const userStore = useUserStore();
const router = useRouter();
const route = useRoute();
const { t } = useI18n();

/** 管理端菜单配置 */
const menuList = computed(() => [
  { path: "/admin/dashboard", title: "menu.admin.dashboard", icon: HomeFilled },
  { path: "/admin/documents", title: "menu.admin.documents", icon: Document },
  { path: "/admin/knowledge", title: "menu.admin.knowledge", icon: Reading },
  { path: "/admin/repairs", title: "menu.admin.repairs", icon: Tools },
  { path: "/admin/courses", title: "menu.admin.courses", icon: Management },
  { path: "/admin/announcements", title: "menu.admin.announcements", icon: Bell },
  { path: "/admin/agent", title: "menu.admin.agent", icon: Setting },
  { path: "/admin/evaluation", title: "menu.admin.evaluation", icon: DataAnalysis }
]);

/** 当前激活菜单 */
const activeMenu = computed(() => route.path);

/** 当前页面标题（用于面包屑） */
const currentTitle = computed(() => {
  const matched = menuList.value.find(m => m.path === route.path);
  return matched ? t(matched.title) : t("menu.admin.dashboard");
});

/** 用户下拉命令 */
const handleUserCommand = (cmd: string) => {
  if (cmd === "logout") {
    userStore.setToken("");
    userStore.setLoginName("");
    router.replace(LOGIN_URL);
  }
};
</script>

<style lang="scss" scoped>
.koi-admin-layout {
  height: 100vh;
  width: 100vw;
}

/* Header */
.koi-admin-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 56px;
  padding: 0 16px;
  border-bottom: 1px solid var(--el-border-color-light);
  background: var(--el-bg-color);
  z-index: 10;
}

/* Body */
.koi-admin-body {
  height: calc(100vh - 56px);
}

/* Aside */
.koi-admin-aside {
  border-right: 1px solid var(--el-border-color-light);
  background: var(--el-bg-color);
  transition: width 0.2s;
  overflow: hidden;
}

.koi-admin-menu {
  border-right: none;
}

/* Main */
.koi-admin-main {
  background: var(--el-bg-color-page, #f5f7fa);
  padding: 16px;
  overflow-y: auto;
}
</style>