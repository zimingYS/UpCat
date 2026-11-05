<template>
  <el-container class="admin-layout">
    <!-- Header -->
    <el-header class="admin-header">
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
        <Dark></Dark>
        <Language></Language>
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

    <el-container class="admin-body">
      <!-- Aside -->
      <el-aside :width="globalStore.isCollapse ? '64px' : '220px'" class="admin-aside">
        <el-scrollbar>
          <el-menu
            :default-active="activeMenu"
            :collapse="globalStore.isCollapse"
            :collapse-transition="false"
            class="admin-menu"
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
      <el-main class="admin-main">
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
  HomeFilled, Document, Reading, Tools, Management, Bell, Setting, DataAnalysis, User, Calendar
} from "@element-plus/icons-vue";
import useGlobalStore from "@/stores/modules/global.ts";
import useUserStore from "@/stores/modules/user.ts";
import { LOGIN_URL } from "@/config/index.ts";
import logo from "@/assets/images/logo/logo.webp";
import avatar from "@/assets/images/logo/logo.webp";
import Dark from "@/layouts/components/Header/components/Dark.vue";
import Language from "@/layouts/components/Header/components/Language.vue";

const globalStore = useGlobalStore();
const userStore = useUserStore();
const router = useRouter();
const route = useRoute();
const { t } = useI18n();

/** 管理端菜单配置（按角色过滤，roles 为空表示全部管理员可见） */
const menuList = computed(() => {
  const allMenus = [
    { path: "/admin/dashboard", title: "menu.admin.dashboard", icon: HomeFilled, roles: [] as string[] },
    { path: "/admin/documents", title: "menu.admin.documents", icon: Document, roles: ["knowledge_admin", "system_admin"] },
    { path: "/admin/knowledge", title: "menu.admin.knowledge", icon: Reading, roles: ["knowledge_admin", "system_admin"] },
    { path: "/admin/repairs", title: "menu.admin.repairs", icon: Tools, roles: ["service_admin", "system_admin"] },
    { path: "/admin/courses", title: "menu.admin.courses", icon: Management, roles: ["service_admin", "system_admin"] },
    { path: "/admin/announcements", title: "menu.admin.announcements", icon: Bell, roles: ["service_admin", "system_admin"] },
    { path: "/admin/agent", title: "menu.admin.agent", icon: Setting, roles: ["knowledge_admin", "system_admin"] },
    { path: "/admin/evaluation", title: "menu.admin.evaluation", icon: DataAnalysis, roles: ["knowledge_admin", "system_admin"] },
    { path: "/admin/users", title: "menu.admin.users", icon: User, roles: ["system_admin"] },
    { path: "/admin/dictionaries", title: "menu.admin.dictionaries", icon: Document, roles: ["system_admin"] },
    { path: "/admin/semesters", title: "menu.admin.semesters", icon: Calendar, roles: ["service_admin", "system_admin"] },
    { path: "/admin/workflows", title: "menu.admin.workflows", icon: Document, roles: ["knowledge_admin", "system_admin"] }
  ]
  return allMenus.filter(m => m.roles.length === 0 || m.roles.some(r => userStore.roles.includes(r)))
});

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
.admin-layout {
  height: 100vh;
  width: 100vw;
}

/* Header */
.admin-header {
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
.admin-body {
  height: calc(100vh - 56px);
}

/* Aside */
.admin-aside {
  border-right: 1px solid var(--el-border-color-light);
  background: var(--el-bg-color);
  transition: width 0.2s;
  overflow: hidden;
}

.admin-menu {
  border-right: none;
}

/* Main */
.admin-main {
  background: var(--el-bg-color-page, #f5f7fa);
  padding: 16px;
  overflow-y: auto;
}
</style>