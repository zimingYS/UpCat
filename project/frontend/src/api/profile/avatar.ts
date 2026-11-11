/**
 * 头像 API —— 内置头像库 / 上传 / 设置 / 恢复默认
 * 对接 Rust 后端 /api/v1/avatars/* 与 /api/v1/me/avatar
 */
import { request } from "@/utils/request.ts";

/** 内置头像项 */
export interface PresetAvatar {
  key: string;
  url: string;
}

/** 内置头像库响应（含规格约定） */
export interface PresetListResult {
  items: PresetAvatar[];
  /** 规定的头像输出规格：宽高像素（512×512） */
  size: number;
  /** 规定的输出格式 */
  format: string;
}

/** 头像设置结果 */
export interface AvatarResult {
  avatar_url: string | null;
}

/** 获取内置头像库列表 */
export const getAvatarPresetsApi = (): Promise<PresetListResult> => {
  return request<PresetListResult>({ url: "/avatars/presets", method: "get" });
};

/** 选用内置头像 */
export const setPresetAvatarApi = (preset: string): Promise<AvatarResult> => {
  return request<AvatarResult>({ url: "/me/avatar", method: "put", data: { preset } });
};

/** 上传裁剪后的头像（multipart，前端统一输出 512×512 JPEG） */
export const uploadAvatarApi = (file: Blob): Promise<AvatarResult> => {
  const form = new FormData();
  form.append("file", file, "avatar.jpg");
  return request<AvatarResult>({
    url: "/me/avatar",
    method: "post",
    data: form,
    headers: { "Content-Type": "multipart/form-data" },
  });
};

/** 恢复默认头像（清空 avatar_url 并删除上传文件） */
export const removeAvatarApi = (): Promise<AvatarResult> => {
  return request<AvatarResult>({ url: "/me/avatar", method: "delete" });
};
