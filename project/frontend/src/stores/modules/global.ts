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
      glassMode: true,
      /** 液态玻璃默认开关：新访客 / 未手动切换过的用户，进入站点按此值初始化（默认开启） */
      glassDefault: true,
      /** 用户是否手动切换过玻璃开关：为 true 时尊重其选择，不再套用默认值 */
      glassUserSet: false,
      /** 用户自选壁纸 id（见 config/wallpapers.ts）。空串 = 跟随站点分配/默认 */
      wallpaperPick: "",
      /** 液态玻璃可调参数（折射/雾度/色散/背景清晰度/高光强度/色温），默认对齐登录页 clear 材质 */
      glassTuning: {
        refraction: 0.65,
        blur: 0.12,
        dispersion: 0.35,
        backgroundBlur: 0,
        specular: 1,
        warmth: 0
      },
      /** 调参迁移标记：false = 持久化里还是旧默认（厚材质+模糊背景），启动时重置一次 */
      glassTuningV2: false,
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