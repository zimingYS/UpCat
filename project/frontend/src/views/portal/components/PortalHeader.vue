<template>
  <el-header class="portal-header">
    <div class="flex flex-items-center h-100%">
      <el-icon class="portal-collapse" :title="$t('menu.portal.collapse')" @click="emit('toggleCollapse')">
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
              <el-dropdown-item command="console">{{ $t("menu.portal.navConsole") }}</el-dropdown-item>
              <el-dropdown-item command="logout" divided>{{ $t("menu.portal.navLogout") }}</el-dropdown-item>
            </el-dropdown-menu>
          </template>
        </el-dropdown>
      </template>
    </div>
  </el-header>
</template>

<script setup lang="ts">
import { useRouter } from "vue-router";
import { Fold, Expand, Search, Bell } from "@element-plus/icons-vue";
import useUserStore from "@/stores/modules/user.ts";
import { LOGIN_URL, REGISTER_URL, HOME_URL } from "@/config/index.ts";
import logo from "@/assets/images/logo/logo.webp";
import avatar from "@/assets/images/logo/logo.webp";
import Dark from "@/layouts/components/Header/components/Dark.vue";
import Language from "@/layouts/components/Header/components/Language.vue";
import ThemeColor from "@/views/login/components/ThemeColor.vue";

defineProps<{ isCollapse: boolean }>();
const emit = defineEmits<{ (e: "toggleCollapse"): void }>();

const userStore = useUserStore();
const router = useRouter();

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
@media (max-width: 768px) {
  .portal-search {
    display: none;
  }
}
</style>