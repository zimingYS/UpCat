/**
 * Axios 请求封装 —— 对接 Rust 后端
 *
 * 约定 Rust 后端返回统一格式：
 *   { code: number, data: any, message: string }
 * code === 200 视为成功，取 data；否则抛出业务错误。
 *
 * 登录成功返回 data: { tokenValue: string }
 * 验证码返回 data: { codeKey: string, captchaPicture: string(base64/url) }
 *
 * baseURL 走 Vite 代理：前端 /api/* → http://127.0.0.1:8080/*
 */
import axios, { type AxiosInstance, type AxiosRequestConfig, type InternalAxiosRequestConfig } from "axios";
import { ElMessage } from "element-plus";
import { getToken } from "@/utils/storage.ts";
import { LOGIN_URL } from "@/config/index.ts";

const service: AxiosInstance = axios.create({
  baseURL: import.meta.env.VITE_WEB_BASE_API || "/api",
  timeout: 15000
});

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
    if (res.code === 200) {
      return res.data;
    }
    // 业务错误
    ElMessage.closeAll();
    ElMessage({ type: "error", message: res.message || "请求失败", showClose: true });
    // 401: 登录态失效
    if (res.code === 401) {
      const redirect = encodeURIComponent(window.location.pathname);
      window.location.href = `${LOGIN_URL}?redirect=${redirect}`;
    }
    return Promise.reject(new Error(res.message || "Error"));
  },
  (error) => {
    ElMessage.closeAll();
    let msg = "网络异常，请稍后重试";
    if (error.response) {
      const status = error.response.status;
      if (status === 0 || status === 502 || status === 503 || status === 504) {
        msg = "后端服务未启动或不可达，请确认 Rust 后端已运行";
      } else if (status === 404) {
        msg = "接口不存在 (404)，请检查后端路由";
      } else if (status === 401) {
        msg = "登录已过期，请重新登录";
        const redirect = encodeURIComponent(window.location.pathname);
        window.location.href = `${LOGIN_URL}?redirect=${redirect}`;
      } else {
        msg = error.response.data?.message || `请求错误 (${status})`;
      }
    } else if (error.code === "ERR_NETWORK") {
      msg = "无法连接后端服务，请确认 Rust 后端已运行 (默认 http://127.0.0.1:8080)";
    }
    ElMessage({ type: "error", message: msg, showClose: true, duration: 3000 });
    return Promise.reject(error);
  }
);

/** 统一请求方法 */
export const request = <T = any>(config: AxiosRequestConfig): Promise<T> => {
  return service(config) as unknown as Promise<T>;
};

export default service;