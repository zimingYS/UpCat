<template>
  <div class="w-screen h-screen flex flex-items-center flex-justify-center bg-gray-50 dark:bg-#0C0C0C">
    <el-card class="w-400px text-center" shadow="always">
      <template #header>
        <div class="flex flex-items-center flex-justify-center">
          <el-image class="rounded-full w-36px h-36px m-r-8px" :src="logo" />
          <span class="font-500 text-xl">{{ $t("menu.login.title") }}</span>
        </div>
      </template>
      <el-result icon="success" :title="$t('msg.loginSuccess')" :sub-title="`${$t('menu.home.welcome')}，${userStore.loginName || 'admin'}`">
        <template #extra>
          <el-button type="primary" round @click="handleLogout">{{ $t("button.logout") }}</el-button>
        </template>
      </el-result>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { useRouter } from "vue-router";
import useUserStore from "@/stores/modules/user.ts";
import { LOGIN_URL } from "@/config/index.ts";
import logo from "@/assets/images/logo/logo.webp";
import { useI18n } from "vue-i18n";

const { t } = useI18n();
const userStore = useUserStore();
const router = useRouter();

const handleLogout = () => {
  userStore.setToken("");
  userStore.setLoginName("");
  router.replace(LOGIN_URL);
};
</script>

<style lang="scss" scoped></style>