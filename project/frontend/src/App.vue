<template>
  <el-config-provider :locale="locale" :size="dimension">
    <router-view></router-view>
    <!-- 全局自定义光标：圆点 + 延迟光环，仅精确指针设备启用 -->
    <CustomCursor />
  </el-config-provider>
</template>

<script setup lang="ts">
import { onMounted, nextTick, computed, watch } from "vue";
import { useI18n } from "vue-i18n";
import { getBrowserLang } from "@/utils/index.ts";
import { useTheme } from "@/utils/theme.ts";
import en from "element-plus/es/locale/lang/en";
import zhCn from "element-plus/es/locale/lang/zh-cn";

import useGlobalStore from "@/stores/modules/global.ts";
import { useSiteStore } from "@/stores/modules/site.ts";
import CustomCursor from "@/components/CustomCursor.vue";
const globalStore = useGlobalStore();
const siteStore = useSiteStore();
void siteStore.fetch();

/** 玻璃调参一次性迁移 + 归一化：
 *  1) 旧持久化里是「厚材质 + 模糊背景」，重置为登录页 clear 基准（一次性）；
 *  2) 新增参数（高光强度/色温）在旧持久化里缺失，合并默认值补齐 */
const TUNING_DEFAULTS = { refraction: 0.65, blur: 0.12, dispersion: 0.35, backgroundBlur: 0, specular: 1, warmth: 0 };
if (!globalStore.glassTuningV2) {
  globalStore.$patch({ glassTuning: { ...TUNING_DEFAULTS }, glassTuningV2: true });
} else {
  globalStore.$patch({ glassTuning: { ...TUNING_DEFAULTS, ...globalStore.glassTuning } });
}

/** 液态玻璃默认开启：用户没手动切换过时，进入站点按「默认开关」初始化。
 *  默认值本身可在调节面板里改；手动切换过（glassUserSet）后尊重用户选择。 */
if (!globalStore.glassUserSet) {
  globalStore.glassMode = globalStore.glassDefault !== false;
}

const dimension = computed(() => globalStore.dimension);
const { initThemeConfig } = useTheme();

const i18n = useI18n();

onMounted(() => {
  handleThemeConfig();
  handleI18nConfig();
});

/** 语言配置 */
const locale = computed(() => {
  if (globalStore.language == "zh") return zhCn;
  if (globalStore.language == "en") return en;
  return getBrowserLang() == "zh" ? zhCn : en;
});

/** 初始化语言配置 */
const handleI18nConfig = () => {
  const language = globalStore.language ?? getBrowserLang();
  i18n.locale.value = language;
  globalStore.setGlobalState("language", language);
};

/** 初始化主题配置 */
const handleThemeConfig = () => {
  nextTick(() => {
    initThemeConfig();
  });
};

/** 液态玻璃模式：全局 class 驱动样式层，持久化在 global store */
watch(
  () => globalStore.glassMode,
  (on) => {
    document.documentElement.classList.toggle("glass-mode", !!on);
  },
  { immediate: true }
);

/** 壁纸：写入 CSS 变量，布局背景 / 登录页背景统一从这里取图（lens 折射贴图另有 watch）
 *
 * 取值链：用户自选 > 主界面分配 > 站点默认 > 内置默认。
 * 以前只 watch globalStore.wallpaper，管理端一分配壁纸就把用户切换顶掉，
 * 表现为「壁纸切换失效」；改成 watch 解析后的真实地址后任何一环变化都会重绘。
 */
const mainWallpaperSrc = computed(() =>
  siteStore.wallpaperSrcOf(globalStore.wallpaperPick || siteStore.wallpaperMain || siteStore.wallpaperDefault)
);

watch(
  mainWallpaperSrc,
  (src) => {
    document.documentElement.style.setProperty("--app-wallpaper", `url("${src}")`);
  },
  { immediate: true }
);
</script>

<style scoped></style>
