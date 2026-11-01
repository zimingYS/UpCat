/**
 * 主题运行时同步
 * 布局主题(theme-vars.scss)靠 html class 切换；用户主题色靠 themeColor.ts 写入 CSS 变量
 */
import { ElMessage } from "element-plus";
import { storeToRefs } from "pinia";
import { watch } from "vue";
import { DEFAULT_THEME } from "@/config/index.ts";
import useGlobalStore from "@/stores/modules/global.ts";
import { applyPrimaryColorVars } from "@/utils/themeColor.ts";

/** 保证全局只注册一次 watch */
let themeWatcherInitialized = false;
let autoDarkWatcherInitialized = false;

export const useTheme = () => {
  const globalStore = useGlobalStore();
  const { layout, isDark, themeColor, isGrey, isWeak, asideInverted, headerInverted } = storeToRefs(globalStore);

  const applyGreyOrWeak = () => {
    const html = document.documentElement;
    html.classList.toggle("grey-mode", isGrey.value);
    html.classList.toggle("weak-mode", isWeak.value);
  };

  const applyTheme = () => {
    const html = document.documentElement;
    html.classList.toggle("dark", isDark.value);
    html.style.colorScheme = isDark.value ? "dark" : "light";
    const effectiveHeaderInverted =
      headerInverted.value || (layout.value === "horizontal" && asideInverted.value);
    html.classList.toggle("header-inverted", effectiveHeaderInverted && !isDark.value);
    html.classList.toggle("aside-inverted", asideInverted.value && !isDark.value);
    html.classList.toggle("layout-horizontal", layout.value === "horizontal");
    applyPrimaryColorVars(html, themeColor.value || DEFAULT_THEME, isDark.value);
  };

  const changeGreyOrWeak = (type: "grey" | "weak", value: boolean) => {
    const html = document.documentElement;
    html.classList.toggle("grey-mode", type === "grey" && value);
    html.classList.toggle("weak-mode", type === "weak" && value);
    const propName = type === "grey" ? "isWeak" : "isGrey";
    globalStore.setGlobalState(propName, false);
  };

  /** 根据系统偏好判断是否深色 */
  const computeAutoDark = (): boolean => {
    if (typeof window !== "undefined" && window.matchMedia) {
      return window.matchMedia("(prefers-color-scheme: dark)").matches;
    }
    return false;
  };

  /** 根据 darkMode 同步 isDark 实际状态 */
  const syncIsDarkByMode = () => {
    const darkMode = globalStore.darkMode;
    const targetDark = darkMode === "auto" ? computeAutoDark() : darkMode === "dark";
    if (globalStore.isDark !== targetDark) {
      globalStore.setGlobalState("isDark", targetDark);
    }
  };

  if (!themeWatcherInitialized) {
    themeWatcherInitialized = true;
    watch([layout, isDark, themeColor, asideInverted, headerInverted], applyTheme, { immediate: true });
    watch([isGrey, isWeak], applyGreyOrWeak, { immediate: true });
  }

  if (!autoDarkWatcherInitialized) {
    autoDarkWatcherInitialized = true;
    if (typeof window !== "undefined" && window.matchMedia) {
      const mql = window.matchMedia("(prefers-color-scheme: dark)");
      mql.addEventListener("change", () => {
        if (globalStore.darkMode === "auto") {
          syncIsDarkByMode();
          applyTheme();
        }
      });
    }
  }

  const switchDark = () => {
    syncIsDarkByMode();
    applyTheme();
  };

  const changeThemeColor = (val: string | null) => {
    if (!val) {
      val = DEFAULT_THEME;
      ElMessage({ type: "success", message: "主题颜色已重置为默认主题" });
    }
    globalStore.setGlobalState("themeColor", val);
    applyPrimaryColorVars(document.documentElement, val, isDark.value);
  };

  const initThemeConfig = () => {
    syncIsDarkByMode();
    applyTheme();
    applyGreyOrWeak();
  };

  return { initThemeConfig, switchDark, changeThemeColor, changeGreyOrWeak, applyTheme };
};