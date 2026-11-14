<template>
  <el-container ref="lensStageRef" class="layout-wrapper">
    <!-- Header -->
    <el-header class="layout-header">
      <div class="flex flex-items-center h-100% gap-8px">
        <el-icon class="layout-collapse" :title="$t('menu.portal.collapse')" @click="handleToggleCollapse">
          <Fold v-if="!globalStore.isCollapse" />
          <Expand v-else />
        </el-icon>
        <el-image class="rounded-full w-32px h-32px" :src="logo" />
        <span class="font-600 text-lg text-[--el-text-color-primary] <sm:hidden">{{ $t("menu.portal.title") }}</span>
        <span class="end-tag <sm:hidden">{{ $t("menu.portal.role") }}</span>
      </div>
      <div class="flex flex-items-center gap-8px">
        <!-- 个人通知：WebSocket 实时推送，未读角标 -->
        <NotificationBell />
        <div class="flex flex-items-center h-40px p-y-2px p-x-12px bg-#F4F4F5 dark:bg-#141414 border-1px border-solid border-#E4E7ED dark:border-#4C4D4F rounded-20px">
          <ThemeColor></ThemeColor>
          <Language></Language>
          <GlassToggle></GlassToggle>
          <Dark></Dark>
        </div>
        <el-dropdown @command="handleUserCommand">
          <div class="flex flex-items-center gap-6px cursor-pointer">
            <el-avatar :size="28" :src="headerAvatar" />
            <span class="text-14px text-[--el-text-color-primary]">{{ userStore.displayName || userStore.loginName || "student" }}</span>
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
          <nav class="side-nav" :aria-label="$t('menu.portal.side.product')">
            <section v-for="group in menuGroups" :key="group.label">
              <p v-show="!globalStore.isCollapse" class="side-label">{{ $t(group.label) }}</p>
              <router-link
                v-for="item in group.items"
                :key="item.title"
                :to="item.path"
                class="side-item"
                :class="{ active: activeMenu === item.path }"
                :title="$t(item.title)"
                :aria-current="activeMenu === item.path ? 'page' : undefined"
              >
                <el-icon><component :is="item.icon" /></el-icon>
                <span v-show="!globalStore.isCollapse">{{ $t(item.title) }}</span>
              </router-link>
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
import { computed, ref } from "vue";
import { useRouter, useRoute } from "vue-router";
import { useI18n } from "vue-i18n";
import { Fold, Expand } from "@element-plus/icons-vue";
import useGlobalStore from "@/stores/modules/global.ts";
import useUserStore from "@/stores/modules/user.ts";
import { LOGIN_URL } from "@/config/index.ts";
import logo from "@/assets/images/logo/UpCat.jpg";
import NotificationBell from "@/components/NotificationBell.vue";
import avatar from "@/assets/images/logo/UpCat.jpg";
import Dark from "@/layouts/components/Header/components/Dark.vue";
import Language from "@/layouts/components/Header/components/Language.vue";
import ThemeColor from "@/views/login/components/ThemeColor.vue";
import GlassToggle from "@/components/GlassToggle.vue";
import FloatingAiChat from "@/components/FloatingAiChat.vue";
import { usePageLens } from "@/composables/usePageLens.ts";
import { usePortalMenu } from "@/composables/usePortalMenu.ts";

const PROFILE_URL = "/profile";

const globalStore = useGlobalStore();

/** 页面级液态玻璃舞台 */
const lensStageRef = ref<HTMLElement | null>(null);
usePageLens(lensStageRef);
const userStore = useUserStore();
/** 顶栏头像：用户已设置头像优先，未设置回退 logo 占位 */
const headerAvatar = computed(() => userStore.avatarUrl || avatar);
const router = useRouter();
const route = useRoute();
const { t } = useI18n();

/** 侧栏菜单：来自站点配置（网站管理），支持排序/显隐/自定义项与页面开关联动 */
const { menuGroups } = usePortalMenu("student");

const menuPaths = computed(() => menuGroups.value.flatMap((group) => group.items.map((item) => item.path)));

/** 当前激活菜单：取路由 path 顶级段 */
const activeMenu = computed(() => {
  const path = route.path;
  const top = "/" + path.split("/")[1];
  return menuPaths.value.includes(top) ? top : path;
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
/* lens 舞台：canvas 垫在内容之下折射风景，玻璃模式隐藏 CSS 背景层避免重影 */
.layout-wrapper.webgl-ready::before,
.layout-wrapper.webgl-ready::after {
  opacity: 0;
  transition: opacity 0.45s ease;
}
.layout-wrapper :deep(canvas.lg-canvas) {
  z-index: 0;
  border-radius: 0;
}
/* 已交给 lens 折射的表面：清掉自身底色/边框/阴影，
   折射、色散、边缘高光与投影全部由 lens 的 WebGL 画布绘制，
   否则半透明白底会盖在 canvas 上把折射冲淡成「只是模糊」 */
.layout-wrapper.webgl-ready :deep([data-lens-owned]),
.layout-wrapper.webgl-ready :deep([data-lens-support]) {
  background: transparent !important;
  background-color: transparent !important;
  background-image: none !important;
  border-color: transparent !important;
  box-shadow: none !important;
  backdrop-filter: none !important;
  -webkit-backdrop-filter: none !important;
}

.layout-wrapper {
  height: 100vh;
  width: 100vw;
  position: relative;
}

/* 环境背景：书法风景重度模糊垫底，营造氛围而不干扰内容 */
.layout-wrapper::before {
  content: "";
  position: fixed;
  inset: -40px;
  z-index: 0;
  pointer-events: none;
  background: var(--app-wallpaper) center/cover no-repeat;
  filter: blur(22px) saturate(1.12) brightness(1.02);
  transform: scale(1.04);
}
/* 亮色模式：叠浅色雾化层，让主界面基调保持明亮 */
.layout-wrapper::after {
  content: "";
  position: fixed;
  inset: 0;
  z-index: 0;
  pointer-events: none;
  background: color-mix(in srgb, var(--el-bg-color-page) 38%, transparent);
}
html.dark .layout-wrapper::after {
  background: rgba(10, 10, 14, 0.55);
}

.layout-header,
.layout-body {
  position: relative;
  z-index: 1;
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

/* Aside: frosted rail, accent still follows the active theme color */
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

/* Main：半透明，让模糊风景淡淡透出；页面内白卡片保持不透明保证可读 */
.layout-main {
  background: color-mix(in srgb, var(--el-bg-color-page) 12%, transparent);
  padding: 16px;
  overflow-y: auto;
}

@media (max-width: 768px) {
  .layout-search {
    display: none;
  }
}
</style>