// 全局默认配置项
// 首页地址[默认]
export const HOME_URL: string = "/home";

// 登录页地址[默认]
export const LOGIN_URL: string = "/login";

// 注册页地址
export const REGISTER_URL: string = "/register";

// pinia仓库前缀
export const CACHE_PREFIX: string = "app-";

// global 仓库持久化 key（首屏防闪烁脚本经 vite transformIndexHtml 注入同一值，单一来源）
export const GLOBAL_STORE_KEY: string = CACHE_PREFIX + "global";

// Svg本地图片使用 icon- 开头才会生效
export const SVG_PREFIX: string = "icon-";

// 默认主题颜色
export const DEFAULT_THEME: string = "#0071E3";

// 路由白名单地址（无需登录即可访问）
export const ROUTER_WHITE_LIST: string[] = ["/login", "/register"];