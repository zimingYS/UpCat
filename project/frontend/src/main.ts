import { createApp } from "vue";
import App from "./App.vue";

// 路由
import router from "./router";
// ElementPlus
import ElementPlus from "element-plus";
import "element-plus/dist/index.css";
// @ts-ignore
import zhCn from "element-plus/dist/locale/zh-cn.mjs";
import * as ElementPlusIconsVue from "@element-plus/icons-vue";
// ElementPlus 暗黑模式
import "element-plus/theme-chalk/dark/css-vars.css";
// I18n
import I18n from "@/languages/index";
// SVG 雪碧图
// @ts-ignore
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
app.use(router);
app.use(pinia);
app.use(I18n);
app.use(GlobalComponents);
app.use(GlobalDirectives);

app.mount("#app");
