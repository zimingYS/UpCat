import SvgIcon from "./SvgIcon/SvgIcon.vue";
import GlobalIcon from "./GlobalIcon/GlobalIcon.vue";

import type { App, Component } from "vue";

/** 对外暴露插件对象，注册全局组件 */
const components: { [name: string]: Component } = {
  SvgIcon,
  GlobalIcon
};

export default {
  install(app: App) {
    Object.keys(components).forEach((key: string) => {
      app.component(key, components[key]!);
    });
  }
};