/**
 * 认证相关 API —— 对接 Rust 后端
 * 前端 /api/auth/* 经 Vite 代理转发到 Rust 后端 /auth/*
 */
import { request } from "@/utils/request.ts";

/** 登录请求参数 */
export interface LoginParams {
  loginName: string;
  password: string;
  codeKey: string;
  securityCode: string;
}

/** 登录返回数据 */
export interface LoginResult {
  tokenValue: string;
}

/** 验证码返回数据 */
export interface CaptchaResult {
  codeKey: string;
  captchaPicture: string;
}

/** 注册请求参数 */
export interface RegisterParams {
  loginName: string;
  password: string;
  codeKey: string;
  securityCode: string;
}

/** 登录 */
export const loginApi = (data: LoginParams): Promise<LoginResult> => {
  return request<LoginResult>({ url: "/auth/login", method: "post", data });
};

/** 获取图形验证码 */
export const getCaptchaApi = (): Promise<CaptchaResult> => {
  return request<CaptchaResult>({ url: "/auth/captcha", method: "get" });
};

/** 注册 */
export const registerApi = (data: RegisterParams): Promise<any> => {
  return request<any>({ url: "/auth/register", method: "post", data });
};