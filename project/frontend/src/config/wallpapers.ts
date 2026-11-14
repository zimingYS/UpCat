// 壁纸清单：登录页 / 布局背景 / lens WebGL 折射贴图共用同一来源。
// 内置壁纸编译期打进包；管理端上传的壁纸走站点配置（wallpaperLib），运行时合并。
// 新增内置壁纸：把图放进 assets/images/wallpapers/，在这里追加一条即可。
import bg11 from "@/assets/images/wallpapers/bg11.jpg";
import bg2 from "@/assets/images/wallpapers/bg2.jpg";
import bg from "@/assets/images/wallpapers/bg.png";

export interface WallpaperOption {
  id: string;
  /** 内置壁纸的 i18n key（header.wallpaper.*）；上传壁纸为空 */
  label: string;
  /** 上传壁纸的展示名；内置壁纸为空 */
  name?: string;
  src: string;
  /** 内置壁纸不需要删除按钮 */
  builtin?: boolean;
}

export const WALLPAPERS: WallpaperOption[] = [
  { id: "wall-tree", label: "header.wallpaper.tree", src: bg11, builtin: true },
  { id: "wall-meadow", label: "header.wallpaper.meadow", src: bg2, builtin: true },
  { id: "wall-plain", label: "header.wallpaper.plain", src: bg, builtin: true }
];

export const DEFAULT_WALLPAPER: string = WALLPAPERS[0]!.id;

/** 壁纸 id → 图片地址；找不到时回退默认壁纸（避免悬空 id 把页面刷成纯色） */
export const wallpaperSrc = (id: string | undefined | null, list: WallpaperOption[] = WALLPAPERS): string =>
  list.find((w) => w.id === id)?.src ?? list[0]?.src ?? WALLPAPERS[0]!.src;

/** 壁纸展示名（内置走 i18n key，上传用文件名） */
export const wallpaperName = (
  item: WallpaperOption | undefined,
  t: (key: string) => string
): string => {
  if (!item) return "";
  return item.label ? t(item.label) : item.name || item.id;
};
