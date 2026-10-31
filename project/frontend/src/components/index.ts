import KoiSvgIcon from "./KoiSvgIcon/Index.vue";
import KoiGlobalIcon from "./KoiGlobalIcon/Index.vue";

import type { App, Component } from "vue";

/** 对外暴露插件对象，注册全局组件 */
const components: { [name: string]: Component } = {
  KoiSvgIcon,
  KoiGlobalIcon
};

export default {
  install(app: App) {
    Object.keys(components).forEach((key: string) => {
      app.component(key, components[key]!);
    });
  }
};