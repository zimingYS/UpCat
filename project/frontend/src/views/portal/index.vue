<template>
  <div class="w-screen min-h-screen portal-background">
    <div class="glass-overlay-fixed"></div>

    <!-- 顶部导航 -->
    <header class="portal-nav">
      <div class="flex flex-items-center">
        <el-image class="rounded-full w-36px h-36px m-r-10px" :src="logo" />
        <span class="font-600 text-xl text-[--el-text-color-primary]">{{ $t("menu.portal.title") }}</span>
      </div>
      <div class="flex flex-items-center gap-8px">
        <!-- 工具栏：主题色/暗黑/语言 -->
        <div class="flex flex-items-center h-40px p-y-2px p-x-12px bg-#F4F4F5 dark:bg-#141414 border-1px border-solid border-#E4E7ED dark:border-#4C4D4F rounded-20px">
          <KoiThemeColor></KoiThemeColor>
          <KoiLanguage></KoiLanguage>
          <KoiDark></KoiDark>
        </div>
        <!-- 未登录：登录/注册 -->
        <template v-if="!userStore.token">
          <el-button text @click="router.push(LOGIN_URL)">{{ $t("menu.portal.navLogin") }}</el-button>
          <el-button type="primary" round @click="router.push(REGISTER_URL)">{{ $t("menu.portal.navRegister") }}</el-button>
        </template>
        <!-- 已登录：工作台/退出 -->
        <template v-else>
          <el-button type="primary" round @click="router.push(HOME_URL)">{{ $t("menu.portal.navConsole") }}</el-button>
          <el-button text @click="handleLogout">{{ $t("menu.portal.navLogout") }}</el-button>
        </template>
      </div>
    </header>

    <!-- 主体内容 -->
    <main class="portal-main">
      <!-- 浮动插画 -->
      <el-image
        class="portal-illustration animate-float-picture <md:hidden"
        :src="bg"
      />

      <!-- 产品介绍卡片 -->
      <el-card class="portal-card" shadow="always">
        <!-- 标题区 -->
        <div class="flex flex-items-center m-b-16px">
          <div class="portal-icon">🏫</div>
          <div class="m-l-14px">
            <h1 class="portal-h1">{{ $t("menu.portal.subtitle") }}</h1>
            <div class="flex flex-items-center gap-8px m-t-8px flex-wrap-wrap">
              <el-tag type="success" effect="light" round>{{ $t("menu.portal.tags.recommend") }}</el-tag>
              <el-tag type="primary" effect="light" round>{{ $t("menu.portal.tags.difficulty") }}</el-tag>
              <el-tag effect="plain" round>{{ $t("menu.portal.tags.domain") }}</el-tag>
            </div>
          </div>
        </div>

        <!-- 描述 -->
        <p class="portal-text">{{ $t("menu.portal.description") }}</p>

        <!-- 业务痛点 -->
        <h3 class="portal-h3">{{ $t("menu.portal.painTitle") }}</h3>
        <p class="portal-text">{{ $t("menu.portal.pain") }}</p>

        <!-- 核心功能 -->
        <h3 class="portal-h3 m-t-16px">{{ $t("menu.portal.funcTitle") }}</h3>
        <ul class="portal-list">
          <li>{{ $t("menu.portal.func.item1") }}</li>
          <li>{{ $t("menu.portal.func.item2") }}</li>
          <li>{{ $t("menu.portal.func.item3") }}</li>
          <li>{{ $t("menu.portal.func.item4") }}</li>
        </ul>

        <!-- 亮点卡片 -->
        <div class="portal-highlight">
          <div class="portal-highlight-title">{{ $t("menu.portal.highlightTitle") }}</div>
          <p class="portal-text m-t-6px">{{ $t("menu.portal.highlight") }}</p>
        </div>

        <!-- 首版边界 / 主要挑战 -->
        <div class="portal-meta">
          <span class="font-600">{{ $t("menu.portal.scopeTitle") }}：</span>
          <span class="portal-text">{{ $t("menu.portal.scope") }}</span>
        </div>
        <div class="portal-meta m-t-8px">
          <span class="font-600">{{ $t("menu.portal.challengeTitle") }}：</span>
          <span class="portal-text">{{ $t("menu.portal.challenge") }}</span>
        </div>

        <!-- 底部标签 -->
        <div class="flex flex-items-center gap-8px m-t-16px flex-wrap-wrap">
          <el-tag effect="plain" round>{{ $t("menu.portal.footerTags.t1") }}</el-tag>
          <el-tag effect="plain" round>{{ $t("menu.portal.footerTags.t2") }}</el-tag>
          <el-tag effect="plain" round>{{ $t("menu.portal.footerTags.t3") }}</el-tag>
        </div>

        <!-- CTA 按钮 -->
        <div class="flex flex-items-center flex-justify-center gap-12px m-t-24px">
          <el-button type="primary" size="large" round @click="handleTry">{{ $t("menu.portal.ctaTry") }}</el-button>
          <el-button size="large" round @click="router.push(LOGIN_URL)">{{ $t("menu.portal.ctaLogin") }}</el-button>
          <el-button size="large" round plain @click="router.push(REGISTER_URL)">{{ $t("menu.portal.ctaRegister") }}</el-button>
        </div>
      </el-card>
    </main>
  </div>
</template>

<script setup lang="ts">
import { useRouter } from "vue-router";
import useUserStore from "@/stores/modules/user.ts";
import { LOGIN_URL, REGISTER_URL, HOME_URL } from "@/config/index.ts";
import logo from "@/assets/images/logo/logo.webp";
import bg from "@/assets/images/login/bg.png";
import KoiDark from "@/layouts/components/Header/components/Dark.vue";
import KoiLanguage from "@/layouts/components/Header/components/Language.vue";
import KoiThemeColor from "@/views/login/components/KoiThemeColor.vue";

const userStore = useUserStore();
const router = useRouter();

/** 立即体验：已登录进工作台，否则进登录 */
const handleTry = () => {
  if (userStore.token) {
    router.push(HOME_URL);
  } else {
    router.push(LOGIN_URL);
  }
};

const handleLogout = () => {
  userStore.setToken("");
  userStore.setLoginName("");
};
</script>

<style lang="scss" scoped>
.portal-background {
  position: relative;
  overflow-x: hidden;
  min-height: 100vh;
  background:
    radial-gradient(ellipse 700px 500px at 85% 15%, rgba(var(--el-color-primary-rgb), 0.12), transparent 70%),
    radial-gradient(600px circle at 20% 85%, rgba(var(--el-color-primary-rgb), 0.10), transparent 65%),
    radial-gradient(400px circle at 50% 50%, rgba(var(--el-color-primary-rgb), 0.08), transparent 60%),
    var(--el-bg-color-page, #F8F8F8);
}

html.dark .portal-background {
  background:
    radial-gradient(ellipse 700px 500px at 85% 15%, rgba(255, 255, 255, 0.30), transparent 70%),
    radial-gradient(600px circle at 20% 85%, rgba(255, 255, 255, 0.28), transparent 65%),
    radial-gradient(400px circle at 50% 50%, rgba(255, 255, 255, 0.25), transparent 60%),
    #03020c;
}

/* 毛玻璃覆盖层（固定） */
.glass-overlay-fixed {
  position: fixed;
  top: 0;
  left: 0;
  width: 100vw;
  height: 100vh;
  background: rgba(255, 255, 255, 0.06);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  z-index: 0;
  pointer-events: none;
}

html.dark .glass-overlay-fixed {
  background: rgba(0, 0, 0, 0.15);
}

/* 顶部导航 */
.portal-nav {
  position: relative;
  z-index: 10;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 16px 32px;
  max-width: 1200px;
  margin: 0 auto;
}

/* 主体 */
.portal-main {
  position: relative;
  z-index: 2;
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 8px 20px 48px;
}

/* 浮动插画 */
.portal-illustration {
  width: 320px;
  height: 280px;
  margin-bottom: 16px;
}

/* 介绍卡片 */
.portal-card {
  width: 100%;
  max-width: 720px;
  border-radius: 16px;
  background: rgba(255, 255, 255, 0.75);
  backdrop-filter: blur(18px);
  -webkit-backdrop-filter: blur(18px);
  border: 1px solid rgba(255, 255, 255, 0.4);
}

html.dark .portal-card {
  background: rgba(20, 20, 20, 0.7);
  border: 1px solid rgba(255, 255, 255, 0.08);
}

.portal-icon {
  width: 56px;
  height: 56px;
  border-radius: 50%;
  background: #e8f4f8;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 30px;
  flex-shrink: 0;
}

html.dark .portal-icon {
  background: rgba(255, 255, 255, 0.1);
}

.portal-h1 {
  font-size: 22px;
  font-weight: 700;
  color: var(--el-text-color-primary);
  margin: 0;
}

.portal-h3 {
  font-size: 14px;
  font-weight: 500;
  color: var(--el-text-color-secondary);
  margin: 16px 0 6px;
}

.portal-text {
  font-size: 14px;
  line-height: 1.7;
  color: var(--el-text-color-regular);
  margin: 0;
}

.portal-list {
  margin: 0;
  padding-left: 20px;
  li {
    font-size: 14px;
    line-height: 1.9;
    color: var(--el-text-color-regular);
  }
}

.portal-highlight {
  margin-top: 18px;
  padding: 14px 16px;
  background: #f1f5f9;
  border-radius: 10px;
  border-left: 3px solid var(--el-color-primary);
}

html.dark .portal-highlight {
  background: rgba(255, 255, 255, 0.05);
}

.portal-highlight-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--el-color-primary);
}

.portal-meta {
  font-size: 13px;
  line-height: 1.7;
  color: var(--el-text-color-regular);
}

/* 浮动动画 */
.animate-float-picture {
  animation: float-picture 5s linear 0ms infinite;
}

@keyframes float-picture {
  0% { transform: translateY(0); }
  50% { transform: translateY(-18px); }
  100% { transform: translateY(0); }
}

@media (max-width: 768px) {
  .portal-nav {
    padding: 12px 16px;
  }
  .portal-card {
    max-width: 100%;
  }
}
</style>