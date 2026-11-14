/**
 * Axios 请求封装 —— 对接 Rust 后端
 *
 * 统一响应包络（对齐 project/docs/api.md §1.2/§1.3）：
 *   成功：{ code: 200|201|202..., message, data, request_id }
 *   错误：{ code, error_code, message, data: null, request_id }
 *
 * code 为 HTTP 状态码（2xx 视为成功），取 data；非 2xx 由拦截器的错误分支处理。
 * 登录成功 data: { access_token, token_type, expires_at, user }
 * 验证码 data: { code_key, captcha_picture }
 *
 * baseURL 走同源代理：前端 /api/v1/* → 后端 /api/v1/*（开发用 Vite proxy，生产用 Nginx）。
 */
import axios, { type AxiosInstance, type AxiosRequestConfig, type InternalAxiosRequestConfig } from "axios";
import { ElMessage } from "element-plus";
import { getToken } from "@/utils/storage.ts";
import useUserStore from "@/stores/modules/user.ts";
import { CACHE_PREFIX, LOGIN_URL, REGISTER_URL } from "@/config/index.ts";
import { HTTP_ERROR_MSG, SERVER_ERROR_STATUSES } from "@/dict/common.ts";

const service: AxiosInstance = axios.create({
  baseURL: import.meta.env.VITE_WEB_BASE_API || "/api/v1",
  timeout: 15000
});

/** 401 跳转去重：并发多个请求同时 401 时只触发一次整页跳转 */
let redirectingToLogin = false;

/**
 * 登录态失效时清理本地登录态（pinia store + 持久化 localStorage 双清）。
 * 不清 token 会形成死循环：路由守卫见 token 把 /login 弹回工作台 →
 * 工作台接口 401 → 拦截器又跳 /login → 守卫再弹回 …… 无限重定向。
 */
const clearAuthState = (): void => {
  try {
    useUserStore().resetUser();
  } catch {
    // pinia 未激活时退化为仅清 localStorage
  }
  try {
    window.localStorage.removeItem(CACHE_PREFIX + "user");
  } catch {
    // ignore
  }
};

/** 请求拦截器：携带 token */
service.interceptors.request.use(
  (config: InternalAxiosRequestConfig) => {
    const token = getToken();
    if (token) {
      config.headers["Authorization"] = `Bearer ${token}`;
    }
    return config;
  },
  (error) => Promise.reject(error)
);

/** 响应拦截器：统一处理返回结构 */
service.interceptors.response.use(
  (response) => {
    const res = response.data;
    // 如果是文件流或非标准结构，直接返回
    if (res === null || typeof res !== "object" || !("code" in res)) {
      return res;
    }
    // 2xx 视为成功（200 查询/更新、201 创建、202 已接受）。
    if (typeof res.code === "number" && res.code >= 200 && res.code < 300) {
      return res.data;
    }
    // 兜底：HTTP 2xx 但业务码非 2xx（理论上不应出现）。
    ElMessage.closeAll();
    ElMessage({ type: "error", message: res.message || HTTP_ERROR_MSG.GENERIC, showClose: true });
    return Promise.reject(new Error(res.message || HTTP_ERROR_MSG.GENERIC));
  },
  (error) => {
    // 用户主动取消（如「停止生成」）不打扰：直接透传给调用方自行处理
    if (axios.isCancel(error)) {
      return Promise.reject(error);
    }
    ElMessage.closeAll();
    let msg: string = HTTP_ERROR_MSG.NETWORK;
    if (error.response) {
      const status = error.response.status;
      const payload = error.response.data;
      const message =
        payload && typeof payload === "object" && typeof payload.message === "string" ? payload.message : "";
      if (SERVER_ERROR_STATUSES.includes(status)) {
        msg = message || HTTP_ERROR_MSG.SERVER_DOWN;
      } else if (status === 401) {
        // 登录态失效：先清本地登录态再跳转，避免「守卫弹回工作台 → 401 → 又跳登录」死循环。
        // 仅当不在登录/注册页时才跳转，避免登录失败时打断表单。
        msg = message || HTTP_ERROR_MSG.TOKEN_EXPIRED;
        clearAuthState();
        const path = window.location.pathname;
        if (path !== LOGIN_URL && path !== REGISTER_URL && !redirectingToLogin) {
          redirectingToLogin = true;
          window.location.href = `${LOGIN_URL}?redirect=${encodeURIComponent(path)}`;
        }
      } else {
        msg = message || `请求错误 (${status})`;
      }
    } else if (error.code === "ERR_NETWORK") {
      msg = HTTP_ERROR_MSG.NETWORK_UNREACHABLE;
    }
    ElMessage({ type: "error", message: msg, showClose: true, duration: 3000 });
    return Promise.reject(error);
  }
);

/** 统一请求方法（默认 unknown：未显式指定返回类型时不得隐式获得 any） */
export const request = <T = unknown>(config: AxiosRequestConfig): Promise<T> => {
  return service(config) as unknown as Promise<T>;
};

export default service;
