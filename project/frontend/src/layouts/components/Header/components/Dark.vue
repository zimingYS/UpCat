<template>
  <div class="hover:bg-[--el-header-icon-hover-bg-color] app-icon w-36px h-36px rounded-md flex flex-justify-center flex-items-center app-scale-i">
    <el-dropdown @command="handleSelectDark" placement="bottom">
      <GlobalIcon v-if="globalStore.isDark" name="icon-sun-line" size="20" />
      <GlobalIcon v-else name="icon-moon-side" size="18" />
      <template #dropdown>
        <el-dropdown-menu>
          <el-dropdown-item command="light" :disabled="globalStore.darkMode === 'light'">
            <div class="flex flex-items-center gap-6px">
              <GlobalIcon name="icon-sun-line" size="16" />
              <span>{{ $t('header.darkModeList.light') }}</span>
            </div>
          </el-dropdown-item>
          <el-dropdown-item command="dark" :disabled="globalStore.darkMode === 'dark'">
            <div class="flex flex-items-center gap-6px">
              <GlobalIcon name="icon-moon-side" size="16" />
              <span>{{ $t('header.darkModeList.dark') }}</span>
            </div>
          </el-dropdown-item>
          <el-dropdown-item command="auto" :disabled="globalStore.darkMode === 'auto'">
            <div class="flex flex-items-center gap-6px">
              <GlobalIcon name="icon-sun-line" size="16" />
              <span>{{ $t('header.darkModeList.auto') }}</span>
            </div>
          </el-dropdown-item>
        </el-dropdown-menu>
      </template>
    </el-dropdown>
  </div>
</template>

<script setup lang="ts">
import { useTheme } from "@/utils/theme.ts";
import useGlobalStore from "@/stores/modules/global.ts";

const globalStore = useGlobalStore();
const { switchDark } = useTheme();

const handleSelectDark = (command: string) => {
  globalStore.setGlobalState("darkMode", command);
  switchDark();
};
</script>

<style lang="scss" scoped></style>