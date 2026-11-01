<template>
  <el-container class="portal-layout">
    <PortalHeader :is-collapse="isCollapse" @toggle-collapse="isCollapse = !isCollapse" />
    <el-container class="portal-body">
      <PortalAside :is-collapse="isCollapse" />
      <el-main class="portal-main">
        <PortalWelcome />
        <!-- 第一行：发起申请 / 我的申请 / AI 办事顾问 -->
        <el-row :gutter="16" class="m-t-16px">
          <el-col :xs="24" :sm="24" :md="8">
            <PortalQuickApply />
          </el-col>
          <el-col :xs="24" :sm="24" :md="10">
            <PortalMyApply />
          </el-col>
          <el-col :xs="24" :sm="24" :md="6">
            <PortalAiAdvisor />
          </el-col>
        </el-row>
        <!-- 第二行：热门办事 / 最新公告 / 我的待办 -->
        <el-row :gutter="16" class="m-t-16px">
          <el-col :xs="24" :sm="24" :md="8">
            <PortalHot />
          </el-col>
          <el-col :xs="24" :sm="24" :md="10">
            <PortalNotice />
          </el-col>
          <el-col :xs="24" :sm="24" :md="6">
            <PortalTodo />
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
import { ref } from "vue";
import { useRouter } from "vue-router";
import useUserStore from "@/stores/modules/user.ts";
import { LOGIN_URL } from "@/config/index.ts";
import PortalHeader from "./components/PortalHeader.vue";
import PortalAside from "./components/PortalAside.vue";
import PortalWelcome from "./components/PortalWelcome.vue";
import PortalQuickApply from "./components/PortalQuickApply.vue";
import PortalMyApply from "./components/PortalMyApply.vue";
import PortalAiAdvisor from "./components/PortalAiAdvisor.vue";
import PortalHot from "./components/PortalHot.vue";
import PortalNotice from "./components/PortalNotice.vue";
import PortalTodo from "./components/PortalTodo.vue";

const userStore = useUserStore();
const router = useRouter();

const isCollapse = ref(false);
</script>

<style lang="scss" scoped>
.portal-layout {
  height: 100vh;
  width: 100%;
  flex-direction: column;
}
.portal-body {
  height: calc(100vh - 56px);
  flex-direction: row;
}
.portal-main {
  background: var(--el-bg-color-page, #f5f7fa);
  padding: 16px;
  overflow-y: auto;
}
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
</style>