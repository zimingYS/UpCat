<template>
  <el-container class="layout-wrapper">
    <!-- Header -->
    <el-header class="layout-header">
      <div class="flex flex-items-center h-100% gap-8px">
        <el-icon class="layout-collapse" :title="$t('menu.portal.collapse')" @click="handleToggleCollapse">
          <Fold v-if="!globalStore.isCollapse" />
          <Expand v-else />
        </el-icon>
        <el-image class="rounded-full w-32px h-32px" :src="logo" />
        <span class="font-600 text-lg text-[--el-text-color-primary] <sm:hidden">{{ $t("menu.portal.title") }}</span>
      </div>
      <el-input
        class="layout-search <md:hidden"
        :placeholder="$t('menu.portal.searchPlaceholder')"
        :prefix-icon="Search"
        clearable
        @keyup.enter="handleSearch"
      />
      <div class="flex flex-items-center gap-8px">
        <el-badge :value="7" :max="99" class="layout-badge">
          <el-icon class="layout-header-icon" @click="router.push(NOTICE_URL)"><Bell /></el-icon>
        </el-badge>
        <div class="flex flex-items-center h-40px p-y-2px p-x-12px bg-#F4F4F5 dark:bg-#141414 border-1px border-solid border-#E4E7ED dark:border-#4C4D4F rounded-20px">
          <ThemeColor></ThemeColor>
          <Language></Language>
          <Dark></Dark>
        </div>
        <template v-if="!userStore.token">
          <el-button text @click="router.push(LOGIN_URL)">{{ $t("menu.portal.navLogin") }}</el-button>
          <el-button type="primary" round @click="router.push(REGISTER_URL)">{{ $t("menu.portal.navRegister") }}</el-button>
        </template>
        <template v-else>
          <el-dropdown @command="handleUserCommand">
            <div class="flex flex-items-center gap-6px cursor-pointer">
              <el-avatar :size="28" :src="avatar" />
              <span class="text-14px text-[--el-text-color-primary]">{{ userStore.loginName || "student" }}</span>
            </div>
            <template #dropdown>
              <el-dropdown-menu>
                <el-dropdown-item command="profile">{{ $t("menu.profile.title") }}</el-dropdown-item>
                <el-dropdown-item command="logout" divided>{{ $t("menu.portal.navLogout") }}</el-dropdown-item>
              </el-dropdown-menu>
            </template>
          </el-dropdown>
        </template>
      </div>
    </el-header>

    <el-container class="layout-body">
      <!-- Aside -->
      <el-aside :width="globalStore.isCollapse ? '64px' : '220px'" class="layout-aside">
        <el-scrollbar>
          <el-menu
            :default-active="activeMenu"
            :collapse="globalStore.isCollapse"
            :collapse-transition="false"
            class="layout-menu"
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
      <el-main class="layout-main">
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
  Fold, Expand, Search, Bell,
  HomeFilled, OfficeBuilding, Document, ChatDotRound, Reading, Calendar, User
} from "@element-plus/icons-vue";
import useGlobalStore from "@/stores/modules/global.ts";
import useUserStore from "@/stores/modules/user.ts";
import { LOGIN_URL, REGISTER_URL } from "@/config/index.ts";
import logo from "@/assets/images/logo/logo.webp";
import avatar from "@/assets/images/logo/logo.webp";
import Dark from "@/layouts/components/Header/components/Dark.vue";
import Language from "@/layouts/components/Header/components/Language.vue";
import ThemeColor from "@/views/login/components/ThemeColor.vue";

const NOTICE_URL = "/notice";
const PROFILE_URL = "/profile";

const globalStore = useGlobalStore();
const userStore = useUserStore();
const router = useRouter();
const route = useRoute();
const { t } = useI18n();

/** 菜单配置：path 对应路由，title 对应 i18n key */
const menuList = computed(() => [
  { path: "/home", title: "menu.home.title", icon: HomeFilled },
  { path: "/hall", title: "menu.hall.title", icon: OfficeBuilding },
  { path: "/mine", title: "menu.mine.title", icon: Document },
  { path: "/ai", title: "menu.ai.title", icon: ChatDotRound },
  { path: "/notice", title: "menu.notice.title", icon: Bell },
  { path: "/regulation", title: "menu.regulation.title", icon: Reading },
  { path: "/todo", title: "menu.todo.title", icon: Calendar },
  { path: "/profile", title: "menu.profile.title", icon: User }
]);

/** 当前激活菜单：取路由 path 顶级段 */
const activeMenu = computed(() => {
  const path = route.path;
  const top = "/" + path.split("/")[1];
  return menuList.value.some(m => m.path === top) ? top : path;
});

/** 折叠/展开 */
const handleToggleCollapse = () => {
  globalStore.setGlobalState("isCollapse", !globalStore.isCollapse);
};

/** 搜索：跳办事大厅并带关键词 */
const handleSearch = () => {
  router.push("/hall");
};

/** 用户下拉命令 */
const handleUserCommand = (cmd: string) => {
  if (cmd === "profile") {
    router.push(PROFILE_URL);
  } else if (cmd === "logout") {
    userStore.setToken("");
    userStore.setLoginName("");
    router.replace(LOGIN_URL);
  }
};

// 避免 unused 警告
void t;
</script>

<style lang="scss" scoped>
.layout-wrapper {
  height: 100vh;
  width: 100vw;
}

/* Header */
.layout-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 56px;
  padding: 0 16px;
  border-bottom: 1px solid var(--el-border-color-light);
  background: var(--el-bg-color);
  z-index: 10;
}

.layout-collapse {
  font-size: 20px;
  cursor: pointer;
  color: var(--el-text-color-regular);
  &:hover {
    color: var(--el-color-primary);
  }
}

.layout-search {
  width: 320px;
  max-width: 40vw;
}

.layout-badge {
  margin-right: 4px;
}

.layout-header-icon {
  font-size: 18px;
  color: var(--el-text-color-regular);
  cursor: pointer;
  &:hover {
    color: var(--el-color-primary);
  }
}

/* Body */
.layout-body {
  height: calc(100vh - 56px);
}

/* Aside */
.layout-aside {
  border-right: 1px solid var(--el-border-color-light);
  background: var(--el-bg-color);
  transition: width 0.2s;
  overflow: hidden;
}

.layout-menu {
  border-right: none;
}

/* Main */
.layout-main {
  background: var(--el-bg-color-page, #f5f7fa);
  padding: 16px;
  overflow-y: auto;
}

@media (max-width: 768px) {
  .layout-search {
    display: none;
  }
}
</style>