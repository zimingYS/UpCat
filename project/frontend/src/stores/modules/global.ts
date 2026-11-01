// 全局配置仓库
import { defineStore } from "pinia";
import { CACHE_PREFIX, DEFAULT_THEME } from "@/config/index.ts";

const globalStore = defineStore("global", {
  persist: {
    key: CACHE_PREFIX + "global",
    storage: localStorage
  },
  state: () => {
    return {
      isFullScreen: false,
      isCollapse: false,
      isColumnFirstCollapse: false,
      menuWidth: 220,
      isDark: false,
      darkMode: "light",
      dimension: "default",
      maximize: false,
      language: "zh",
      themeColor: DEFAULT_THEME,
      layout: "vertical",
      tabsStyle: "google",
      transition: "fade-default",
      uniqueOpened: true,
      isGrey: false,
      isWeak: false,
      asideInverted: false,
      headerInverted: false
    };
  },
  actions: {
    setGlobalState(key: string, value: unknown) {
      this.$patch({ [key]: value });
    },
    setCollapse(value: boolean) {
      this.isCollapse = value;
      return this.isCollapse;
    },
    setColumnFirstCollapse(value: boolean) {
      this.isColumnFirstCollapse = value;
      return this.isColumnFirstCollapse;
    },
    setMenuWidth(value: number) {
      this.menuWidth = value;
      return this.menuWidth;
    },
    setDimension(value: string) {
      this.dimension = value;
    }
  },
  getters: {}
});

export default globalStore;