<template>
  <el-container class="portal-layout">
    <!-- Header -->
    <el-header class="portal-header">
      <div class="flex flex-items-center h-100%">
        <el-icon class="portal-collapse" :title="$t('menu.portal.collapse')" @click="isCollapse = !isCollapse">
          <Fold v-if="!isCollapse" />
          <Expand v-else />
        </el-icon>
        <el-image class="rounded-full w-32px h-32px m-l-8px" :src="logo" />
        <span class="font-600 text-lg m-l-10px text-[--el-text-color-primary]">{{ $t("menu.portal.title") }}</span>
      </div>
      <el-input
        class="portal-search <md:hidden"
        :placeholder="$t('menu.portal.searchPlaceholder')"
        :prefix-icon="Search"
        clearable
      />
      <div class="flex flex-items-center gap-8px">
        <el-badge :value="7" :max="99" class="portal-badge">
          <el-icon class="portal-header-icon"><Bell /></el-icon>
        </el-badge>
        <div class="flex flex-items-center h-40px p-y-2px p-x-12px bg-#F4F4F5 dark:bg-#141414 border-1px border-solid border-#E4E7ED dark:border-#4C4D4F rounded-20px">
          <KoiThemeColor></KoiThemeColor>
          <KoiLanguage></KoiLanguage>
          <KoiDark></KoiDark>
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
                <el-dropdown-item command="console">{{ $t("menu.portal.navConsole") }}</el-dropdown-item>
                <el-dropdown-item command="logout" divided>{{ $t("menu.portal.navLogout") }}</el-dropdown-item>
              </el-dropdown-menu>
            </template>
          </el-dropdown>
        </template>
      </div>
    </el-header>

    <el-container class="portal-body">
      <!-- Aside -->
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

      <!-- Main -->
      <el-main class="portal-main">
        <!-- 欢迎横幅 -->
        <div class="portal-welcome">
          <div class="portal-welcome-content">
            <h2 class="portal-welcome-title">{{ $t("menu.portal.welcome.greeting") }}，{{ userStore.loginName || "同学" }}</h2>
            <p class="portal-welcome-sub">{{ $t("menu.portal.welcome.dateWeather") }}</p>
            <p class="portal-welcome-desc">{{ $t("menu.portal.welcome.summary") }}</p>
            <div class="flex flex-items-center gap-24px m-t-16px flex-wrap-wrap">
              <div class="portal-stat">
                <span class="portal-stat-num">9</span>
                <span class="portal-stat-label">{{ $t("menu.portal.welcome.stats.processing") }}</span>
              </div>
              <div class="portal-stat">
                <span class="portal-stat-num">5</span>
                <span class="portal-stat-label">{{ $t("menu.portal.welcome.stats.todoToday") }}</span>
              </div>
              <div class="portal-stat">
                <span class="portal-stat-num">7</span>
                <span class="portal-stat-label">{{ $t("menu.portal.welcome.stats.unreadNotice") }}</span>
              </div>
            </div>
          </div>
        </div>

        <!-- 第一行：发起申请 / 我的申请 / AI 办事顾问 -->
        <el-row :gutter="16" class="m-t-16px">
          <el-col :xs="24" :sm="24" :md="8">
            <el-card class="portal-card" shadow="never">
              <template #header><span class="portal-card-title">{{ $t("menu.portal.quickTitle") }}</span></template>
              <div
                v-for="(item, idx) in quickApply"
                :key="idx"
                class="portal-line"
                @click="handleFeature"
              >
                <span class="portal-line-title">{{ item.title }}</span>
                <span class="portal-line-desc">{{ item.dept }} · {{ item.count }} 人已办</span>
              </div>
            </el-card>
          </el-col>
          <el-col :xs="24" :sm="24" :md="10">
            <el-card class="portal-card" shadow="never">
              <template #header>
                <div class="flex flex-items-center flex-justify-between">
                  <span class="portal-card-title">{{ $t("menu.portal.myApplyTitle") }}</span>
                  <el-radio-group size="small" v-model="applyTab">
                    <el-radio-button v-for="(tab, idx) in myApplyTabs" :key="idx" :label="idx">{{ tab }}</el-radio-button>
                  </el-radio-group>
                </div>
              </template>
              <div v-for="(item, idx) in filteredApply" :key="idx" class="portal-apply">
                <div class="flex-1 overflow-hidden">
                  <div class="portal-apply-name">{{ item.name }}</div>
                  <div class="portal-apply-step">{{ item.step }} · {{ item.time }}</div>
                </div>
                <el-tag size="small" :type="item.statusType" effect="light">{{ item.status }}</el-tag>
              </div>
            </el-card>
          </el-col>
          <el-col :xs="24" :sm="24" :md="6">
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
          </el-col>
        </el-row>

        <!-- 第二行：热门办事 / 最新公告 / 我的待办 -->
        <el-row :gutter="16" class="m-t-16px">
          <el-col :xs="24" :sm="24" :md="8">
            <el-card class="portal-card" shadow="never">
              <template #header><span class="portal-card-title">{{ $t("menu.portal.hotTitle") }}</span></template>
              <div v-for="(item, idx) in hotList" :key="idx" class="portal-line">
                <span class="portal-line-title">{{ item.name }}</span>
                <span class="portal-line-desc">{{ item.cycle }}</span>
              </div>
            </el-card>
          </el-col>
          <el-col :xs="24" :sm="24" :md="10">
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
          </el-col>
          <el-col :xs="24" :sm="24" :md="6">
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
          </el-col>
        </el-row>

        <!-- 未登录引导 -->
        <div v-if="!userStore.token" class="portal-guest">
          <span>{{ $t("menu.portal.guestHint") }}</span>
          <el-button type="primary" round @click="router.push(LOGIN_URL)">{{ $t("menu.portal.navLogin") }}</el-button>
        </div>

        <div class="portal-footer">{{ $t("menu.portal.footer") }}</div>
      </el-main>
    </el-container>
  </el-container>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { useRouter } from "vue-router";
import { useI18n } from "vue-i18n";
import {
  Fold, Expand, Search, Bell, ChatDotRound,
  HomeFilled, OfficeBuilding, EditPen, Document, Reading, Calendar, User
} from "@element-plus/icons-vue";
import useUserStore from "@/stores/modules/user.ts";
import { LOGIN_URL, REGISTER_URL, HOME_URL } from "@/config/index.ts";
import logo from "@/assets/images/logo/logo.webp";
import avatar from "@/assets/images/logo/logo.webp";
import KoiDark from "@/layouts/components/Header/components/Dark.vue";
import KoiLanguage from "@/layouts/components/Header/components/Language.vue";
import KoiThemeColor from "@/views/login/components/KoiThemeColor.vue";

const userStore = useUserStore();
const router = useRouter();
const { tm } = useI18n();

const isCollapse = ref(false);
const activeMenu = ref("workbench");
const applyTab = ref(0);

const iconMap: Record<string, any> = {
  HomeFilled, OfficeBuilding, EditPen, Document, ChatDotRound, Bell, Reading, Calendar, User
};

const menu = computed(() => tm("menu.portal.menu") as any[]);
const quickApply = computed(() => tm("menu.portal.quickApply") as any[]);
const myApplyTabs = computed(() => tm("menu.portal.myApplyTabs") as any[]);
const myApplyList = computed(() => tm("menu.portal.myApplyList") as any[]);
const aiHot = computed(() => tm("menu.portal.aiHot") as any[]);
const hotList = computed(() => tm("menu.portal.hotList") as any[]);
const noticeList = computed(() => tm("menu.portal.noticeList") as any[]);
const todoList = computed(() => tm("menu.portal.todoList") as any[]);

/** 申请列表按 tab 过滤：0全部 1审批中 2已通过 3已驳回 */
const filteredApply = computed(() => {
  if (applyTab.value === 0) return myApplyList.value;
  const typeMap: Record<number, string> = { 1: "warning", 2: "success", 3: "danger" };
  return myApplyList.value.filter((i: any) => i.statusType === typeMap[applyTab.value]);
});

/** 菜单点击：已登录跳工作台，未登录跳登录 */
const handleMenu = (_index: string) => {
  if (userStore.token) {
    router.push(HOME_URL);
  } else {
    router.push(LOGIN_URL);
  }
};

/** 功能入口：同上 */
const handleFeature = () => {
  if (userStore.token) {
    router.push(HOME_URL);
  } else {
    router.push(LOGIN_URL);
  }
};

const handleUserCommand = (cmd: string) => {
  if (cmd === "console") {
    router.push(HOME_URL);
  } else if (cmd === "logout") {
    userStore.setToken("");
    userStore.setLoginName("");
  }
};
</script>

<style lang="scss" scoped>
.portal-layout {
  height: 100vh;
  width: 100vw;
}

/* Header */
.portal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 56px;
  padding: 0 16px;
  border-bottom: 1px solid var(--el-border-color-light);
  background: var(--el-bg-color);
  z-index: 10;
}

.portal-collapse {
  font-size: 20px;
  cursor: pointer;
  color: var(--el-text-color-regular);
  &:hover {
    color: var(--el-color-primary);
  }
}

.portal-search {
  width: 320px;
  max-width: 40vw;
}

.portal-badge {
  margin-right: 4px;
}

.portal-header-icon {
  font-size: 18px;
  color: var(--el-text-color-regular);
  cursor: pointer;
  &:hover {
    color: var(--el-color-primary);
  }
}

/* Body */
.portal-body {
  height: calc(100vh - 56px);
}

/* Aside */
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

/* Main */
.portal-main {
  background: var(--el-bg-color-page, #f5f7fa);
  padding: 16px;
  overflow-y: auto;
}

/* 欢迎横幅 */
.portal-welcome {
  border-radius: 12px;
  padding: 24px;
  color: #fff;
  background:
    linear-gradient(135deg, rgba(var(--el-color-primary-rgb), 0.92), rgba(var(--el-color-primary-rgb), 0.72)),
    radial-gradient(400px circle at 90% 10%, rgba(255, 255, 255, 0.25), transparent 70%);
}

.portal-welcome-title {
  font-size: 22px;
  font-weight: 700;
  margin: 0;
}

.portal-welcome-sub {
  font-size: 13px;
  opacity: 0.9;
  margin: 6px 0 0;
}

.portal-welcome-desc {
  font-size: 14px;
  opacity: 0.95;
  margin: 8px 0 0;
}

.portal-stat {
  display: flex;
  flex-direction: column;
}

.portal-stat-num {
  font-size: 22px;
  font-weight: 700;
}

.portal-stat-label {
  font-size: 12px;
  opacity: 0.9;
}

/* 卡片 */
.portal-card {
  border-radius: 10px;
  margin-bottom: 0;
}

.portal-card-title {
  font-size: 15px;
  font-weight: 600;
  color: var(--el-text-color-primary);
}

.portal-line {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 9px 0;
  border-bottom: 1px dashed var(--el-border-color-lighter);
  cursor: pointer;
  &:last-child {
    border-bottom: none;
  }
  &:hover .portal-line-title {
    color: var(--el-color-primary);
  }
}

.portal-line-title {
  font-size: 14px;
  color: var(--el-text-color-primary);
}

.portal-line-desc {
  font-size: 12px;
  color: var(--el-text-color-secondary);
}

/* 申请 */
.portal-apply {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 9px 0;
  border-bottom: 1px dashed var(--el-border-color-lighter);
  &:last-child {
    border-bottom: none;
  }
}

.portal-apply-name {
  font-size: 14px;
  color: var(--el-text-color-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.portal-apply-step {
  font-size: 12px;
  color: var(--el-text-color-secondary);
  margin-top: 2px;
}

/* AI */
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

/* 公告 */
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

/* 待办 */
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

/* 未登录引导 */
.portal-guest {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 16px;
  margin-top: 24px;
  padding: 16px;
  border-radius: 10px;
  background: var(--el-color-primary-light-9);
  color: var(--el-text-color-regular);
  font-size: 14px;
}

.portal-footer {
  text-align: center;
  font-size: 12px;
  color: var(--el-text-color-secondary);
  margin-top: 24px;
  padding: 12px 0;
}

@media (max-width: 768px) {
  .portal-search {
    display: none;
  }
}
</style>