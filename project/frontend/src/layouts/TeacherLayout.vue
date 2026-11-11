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
        <span class="end-tag <sm:hidden">{{ $t("menu.teacher.role") }}</span>
      </div>
      <div class="flex flex-items-center gap-8px">
        <!-- 个人通知：WebSocket 实时推送，未读角标 -->
        <NotificationBell />
        <div class="flex flex-items-center h-40px p-y-2px p-x-12px bg-#F4F4F5 dark:bg-#141414 border-1px border-solid border-#E4E7ED dark:border-#4C4D4F rounded-20px">
          <ThemeColor></ThemeColor>
          <Language></Language>
          <Dark></Dark>
        </div>
        <el-dropdown @command="handleUserCommand">
          <div class="flex flex-items-center gap-6px cursor-pointer">
            <el-avatar :size="28" :src="headerAvatar" />
            <span class="text-14px text-[--el-text-color-primary]">{{ userStore.displayName || userStore.loginName || "teacher" }}</span>
          </div>
          <template #dropdown>
            <el-dropdown-menu>
              <el-dropdown-item command="profile">{{ $t("menu.profile.title") }}</el-dropdown-item>
              <el-dropdown-item command="logout" divided>{{ $t("menu.portal.navLogout") }}</el-dropdown-item>
            </el-dropdown-menu>
          </template>
        </el-dropdown>
      </div>
    </el-header>

    <el-container class="layout-body">
      <!-- Aside -->
      <el-aside :width="globalStore.isCollapse ? '76px' : '232px'" class="layout-aside">
        <el-scrollbar class="side-scroll">
          <nav class="side-nav" :aria-label="$t('menu.teacher.role')">
            <section v-for="group in menuGroups" :key="group.label">
              <p v-show="!globalStore.isCollapse" class="side-label">{{ $t(group.label) }}</p>
              <button
                v-for="item in group.items"
                :key="item.path"
                type="button"
                class="side-item"
                :class="{ active: activeMenu === item.path }"
                :title="$t(item.title)"
                :aria-current="activeMenu === item.path ? 'page' : undefined"
                @click="router.push(item.path)"
              >
                <el-icon><component :is="item.icon" /></el-icon>
                <span v-show="!globalStore.isCollapse">{{ $t(item.title) }}</span>
              </button>
            </section>
          </nav>
        </el-scrollbar>
        <button type="button" class="side-fold" :title="$t('menu.portal.collapse')" @click="handleToggleCollapse">
          <el-icon><Fold v-if="!globalStore.isCollapse" /><Expand v-else /></el-icon>
        </button>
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

    <!-- 浮动 AI 对话窗口：三端共存，可拖拽可收起 -->
    <FloatingAiChat />
  </el-container>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { useRouter, useRoute } from "vue-router";
import { useI18n } from "vue-i18n";
import {
  Fold, Expand,
  HomeFilled, User, TrendCharts, OfficeBuilding, Document, Reading, ChatDotRound, Avatar
} from "@element-plus/icons-vue";
import useGlobalStore from "@/stores/modules/global.ts";
import useUserStore from "@/stores/modules/user.ts";
import { LOGIN_URL } from "@/config/index.ts";
import logo from "@/assets/images/logo/UpCat.jpg";
import NotificationBell from "@/components/NotificationBell.vue";
import avatar from "@/assets/images/logo/UpCat.jpg";
import Dark from "@/layouts/components/Header/components/Dark.vue";
import Language from "@/layouts/components/Header/components/Language.vue";
import ThemeColor from "@/views/login/components/ThemeColor.vue";
import FloatingAiChat from "@/components/FloatingAiChat.vue";

const PROFILE_URL = "/teacher/profile";

const globalStore = useGlobalStore();
const userStore = useUserStore();
/** 顶栏头像：用户已设置头像优先，未设置回退 logo 占位 */
const headerAvatar = computed(() => userStore.avatarUrl || avatar);
const router = useRouter();
const route = useRoute();
const { t } = useI18n();

/** 教师端侧栏分组，路径与 /teacher/* 路由一一对应 */
const menuGroups = computed(() => [
  {
    label: "menu.teacher.side.work",
    items: [
      { path: "/teacher/board", title: "menu.teacher.side.board", icon: HomeFilled },
      { path: "/teacher/students", title: "menu.teacher.side.students", icon: User },
      { path: "/teacher/reports", title: "menu.teacher.side.reports", icon: TrendCharts }
    ]
  },
  {
    label: "menu.teacher.side.service",
    items: [
      { path: "/teacher/jobs", title: "menu.teacher.side.jobs", icon: OfficeBuilding },
      { path: "/teacher/resumes", title: "menu.teacher.side.resumes", icon: Document },
      { path: "/teacher/articles", title: "menu.teacher.side.articles", icon: Reading }
    ]
  },
  {
    label: "menu.teacher.side.account",
    items: [
      { path: "/teacher/chat", title: "menu.teacher.side.chat", icon: ChatDotRound },
      { path: "/teacher/profile", title: "menu.teacher.side.profile", icon: Avatar }
    ]
  }
]);

const menuPaths = computed(() => menuGroups.value.flatMap((group) => group.items.map((item) => item.path)));

/** 当前激活菜单：详情等子路由按最长前缀命中父级菜单 */
const activeMenu = computed(() => {
  const path = route.path;
  const hit = menuPaths.value
    .filter((menuPath) => path === menuPath || path.startsWith(`${menuPath}/`))
    .sort((a, b) => b.length - a.length)[0];
  return hit ?? path;
});

/** 折叠/展开 */
const handleToggleCollapse = () => {
  globalStore.setGlobalState("isCollapse", !globalStore.isCollapse);
};

/** 用户下拉命令 */
const handleUserCommand = (cmd: string) => {
  if (cmd === "profile") {
    router.push(PROFILE_URL);
  } else if (cmd === "logout") {
    // 一次性清空用户态（token / 账号 / 角色 / userId），避免残留角色影响守卫判断
    userStore.resetUser();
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

.end-tag {
  font-size: 13px;
  color: var(--el-text-color-secondary);
  margin-left: 8px;
}

/* Body */
.layout-body {
  height: calc(100vh - 56px);
}

/* Aside: frosted rail, 与学生端一致 */
.layout-aside {
  display: flex;
  flex-direction: column;
  border-right: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  background: color-mix(in srgb, var(--el-bg-color) 82%, transparent);
  backdrop-filter: blur(18px);
  transition: width 0.22s ease;
  overflow: hidden;
}

.side-scroll {
  flex: 1;
}

.side-nav {
  padding: 12px 0;
}

.side-label {
  margin: 14px 18px 4px;
  font-size: 12px;
  line-height: 1.4;
  color: var(--el-text-color-secondary);
}

.side-item {
  display: flex;
  align-items: center;
  gap: 10px;
  width: calc(100% - 16px);
  height: 36px;
  margin: 2px 8px;
  padding: 0 10px;
  border: 0;
  border-radius: 10px;
  background: transparent;
  color: var(--el-text-color-regular);
  font: inherit;
  font-size: 14px;
  text-align: left;
  cursor: pointer;
  transition: background-color 0.18s ease, color 0.18s ease;
}

.side-item:hover {
  background: color-mix(in srgb, var(--el-color-primary) 8%, transparent);
}

.side-item.active {
  background: color-mix(in srgb, var(--el-color-primary) 16%, var(--el-bg-color));
  color: var(--el-color-primary);
  font-weight: 600;
}

.side-item:focus-visible,
.side-fold:focus-visible {
  outline: 2px solid var(--el-color-primary);
  outline-offset: 1px;
}

.side-fold {
  height: 44px;
  margin: 4px 8px 8px;
  border: 0;
  border-radius: 10px;
  background: transparent;
  color: var(--el-text-color-secondary);
  cursor: pointer;
}

.side-fold:hover {
  background: color-mix(in srgb, var(--el-color-primary) 8%, transparent);
  color: var(--el-color-primary);
}

html.dark .layout-aside {
  background: color-mix(in srgb, var(--el-bg-color) 90%, transparent);
}

@media (prefers-reduced-motion: reduce) {
  .layout-aside,
  .side-item,
  .side-fold {
    transition: none;
  }
}

/* Main */
.layout-main {
  background: var(--el-bg-color-page, #f5f7fa);
  padding: 16px;
  overflow-y: auto;
}
</style>