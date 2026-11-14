/**
 * 站点外观 API —— 壁纸库上传 / 删除，站点配置读写。
 * 对接 Rust 后端 /api/v1/site/* 与 /api/v1/admin/site/*
 */
import { request } from "@/utils/request.ts";
import type { MenuOverrideItem, UploadedWallpaper, WallpaperAssign } from "@/stores/modules/site.ts";
import type { Portal } from "@/config/menus.ts";

export interface SiteConfigPayload {
  wallpapers: WallpaperAssign;
  wallpaperLib: UploadedWallpaper[];
  wallpaperHidden: string[];
  menus: Partial<Record<Portal, MenuOverrideItem[]>>;
  pages: { disabled?: string[] };
}

/** 保存站点配置（可只传部分键，后端按 key 逐个 upsert） */
export const saveSiteConfigApi = (
  data: Partial<Pick<SiteConfigPayload, "wallpapers" | "wallpaperHidden" | "menus" | "pages">>
): Promise<{ saved: string[] }> => request({ url: "/admin/site/config", method: "put", data });

/** 上传壁纸（multipart，前端已压缩到长边 2560） */
export const uploadWallpaperApi = (file: Blob, fileName = "wallpaper.jpg"): Promise<{ item: UploadedWallpaper; library: UploadedWallpaper[] }> => {
  const form = new FormData();
  form.append("file", file, fileName);
  return request({
    url: "/admin/site/wallpapers",
    method: "post",
    data: form,
    headers: { "Content-Type": "multipart/form-data" }
  });
};

/**
 * 删除壁纸。
 * - 上传壁纸：删文件 + 移出壁纸库；
 * - 内置壁纸：记入隐藏名单（图编译进包，不能物理删除）。
 * 两种情况后端都会清空 default/login/main 里对它的引用。
 */
export const deleteWallpaperApi = (
  id: string
): Promise<{ library: UploadedWallpaper[]; wallpapers: WallpaperAssign; hidden: string[] }> =>
  request({ url: `/admin/site/wallpapers/${id}`, method: "delete" });

/** 恢复被删除的内置壁纸（清空隐藏名单） */
export const restoreBuiltinWallpapersApi = (): Promise<{ saved: string[] }> =>
  saveSiteConfigApi({ wallpaperHidden: [] });
