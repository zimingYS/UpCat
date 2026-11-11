/**
 * 认证相关 API —— 对接 Rust 后端
 * 前端 /api/v1/auth/* 经同源代理转发到后端 /api/v1/auth/*
 */
import { request } from "@/utils/request.ts";

/** 登录请求参数（字段名对齐后端契约） */
export interface LoginParams {
  username: string;
  password: string;
  code_key: string;
  security_code: string;
}

/** 登录返回用户摘要 */
export interface LoginUser {
  id: string;
  username: string;
  display_name: string | null;
  /** 头像相对路径（内置头像库或上传头像），null = 未设置 */
  avatar_url?: string | null;
  roles: string[];
  student_no?: string | null;
}

/** 登录返回数据 */
export interface LoginResult {
  access_token: string;
  token_type: string;
  expires_at: string;
  user: LoginUser;
}

/** 验证码返回数据 */
export interface CaptchaResult {
  code_key: string;
  captcha_picture: string;
}

/** 注册请求参数 */
export interface RegisterParams {
  username: string;
  password: string;
  display_name?: string;
  code_key: string;
  security_code: string;
}

/** 注册返回数据 */
export interface RegisterResult {
  id: string;
  username: string;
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
export const registerApi = (data: RegisterParams): Promise<RegisterResult> => {
  return request<RegisterResult>({ url: "/auth/register", method: "post", data });
};
