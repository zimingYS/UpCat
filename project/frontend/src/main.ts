import { createApp } from "vue";
import App from "./App.vue";

// 路由
import router from "./router";
// ElementPlus
import ElementPlus from "element-plus";
import "element-plus/dist/index.css";
// 从 es 路径导入以获得语言包类型声明（dist/locale/*.mjs 无伴随 d.ts）
import zhCn from "element-plus/es/locale/lang/zh-cn";
import * as ElementPlusIconsVue from "@element-plus/icons-vue";
// ElementPlus 暗黑模式
import "element-plus/theme-chalk/dark/css-vars.css";
// I18n
import I18n from "@/languages/index";
// SVG 雪碧图（虚拟模块声明见 env.d.ts）
import "virtual:svg-icons-register";
// animate.css
import "animate.css";
// pinia
import pinia from "./stores/index.ts";
// 全局样式
import "@/styles/index.scss";
// 全局组件
import GlobalComponents from "@/components/index.ts";
// 全局自定义指令
import GlobalDirectives from "@/directives/index";
// uno.css 放最后，防止覆盖 ElementPlus
import "uno.css";

const app = createApp(App);

app.use(ElementPlus, { locale: zhCn });
// 注册 ElementPlus 所有图标
for (const [key, component] of Object.entries(ElementPlusIconsVue)) {
  app.component(key, component);
}
// pinia 必须先于 router 安装：vue-router 在 app.use(router) 时同步触发初始导航，
// 路由 redirect/守卫里的 useUserStore() 需要已激活的 pinia，否则 prod 构建下
// 直接抛 "Cannot read properties of undefined (reading '_s')" 中断 main.ts，应用永远无法挂载。
app.use(pinia);
app.use(router);
app.use(I18n);
app.use(GlobalComponents);
app.use(GlobalDirectives);

app.mount("#app");
