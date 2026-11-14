/** 站点配置 store：壁纸库与分配 / 三端菜单 / 页面开关（管理端「网站管理」的数据源）。
 *
 * `GET /api/v1/site/config` 公开可读（登录页未登录取壁纸）；
 * 壁纸取值优先级：用户自选 > 该场景分配 > 站点默认 > 内置默认；
 * 菜单渲染合并规则：后端该端数组存在则完全托管，否则回退内置注册表；
 * 页面开关按路径前缀匹配（父级开关同时拦住详情子路由）。
 */
import { defineStore } from "pinia";
import { request } from "@/utils/request.ts";
import { DEFAULT_MENUS, PAGE_REGISTRY, defaultGroupOrder, type MenuDef, type Portal } from "@/config/menus.ts";
import { WALLPAPERS, wallpaperSrc, type WallpaperOption } from "@/config/wallpapers.ts";

export interface MenuOverrideItem extends Partial<MenuDef> {
  key: string;
  visible?: boolean;
  disabled?: boolean;
}

/** 管理端上传的壁纸（后端 `wallpaper_lib`） */
export interface UploadedWallpaper {
  id: string;
  name: string;
  url: string;
}

export interface WallpaperAssign {
  /** 登录页默认壁纸 */
  defaultLogin?: string;
  /** 主界面默认壁纸 */
  defaultMain?: string;
  /** 旧版单一默认壁纸（历史数据兼容，读取时作为两个场景的回退） */
  default?: string;
  /** 旧版场景分配（历史数据兼容） */
  login?: string;
  main?: string;
}

interface SiteConfig {
  wallpapers: WallpaperAssign;
  wallpaperLib: UploadedWallpaper[];
  /** 已删除的内置壁纸 id（内置图编译进包，删除即隐藏） */
  wallpaperHidden: string[];
  menus: Partial<Record<Portal, MenuOverrideItem[]>>;
  pages: { disabled?: string[] };
}

const EMPTY = (): SiteConfig => ({
  wallpapers: {},
  wallpaperLib: [],
  wallpaperHidden: [],
  menus: {},
  pages: {}
});

/** 后端菜单项 → 内置注册表形状（补默认值），保证渲染端无分支 */
const normalize = (raw: MenuOverrideItem): MenuDef => ({
  key: raw.key,
  path: raw.path ?? "",
  title: raw.title ?? raw.key,
  icon: raw.icon ?? "Opportunity",
  group: raw.group ?? "",
  builtin: raw.builtin ?? false
});

export const useSiteStore = defineStore("site", {
  state: () => ({
    config: EMPTY() as SiteConfig,
    loaded: false
  }),
  getters: {
    /** 登录页默认壁纸（兼容旧配置的 login / default 键） */
    wallpaperLogin(state): string {
      const w = state.config.wallpapers ?? {};
      return w.defaultLogin || w.login || w.default || "";
    },
    /** 主界面默认壁纸（兼容旧配置的 main / default 键） */
    wallpaperMain(state): string {
      const w = state.config.wallpapers ?? {};
      return w.defaultMain || w.main || w.default || "";
    },
    /** 「默认」徽标指向主界面默认壁纸（切换面板只展示一个默认角标） */
    wallpaperDefault(state): string {
      const w = state.config.wallpapers ?? {};
      return w.defaultMain || w.main || w.default || "";
    },
    /** 内置 + 上传，剔除已删除的内置壁纸；切换面板与壁纸库统一取这份 */
    wallpaperOptions(state): WallpaperOption[] {
      const hidden = new Set(state.config.wallpaperHidden ?? []);
      const uploaded = (state.config.wallpaperLib ?? []).map<WallpaperOption>((w) => ({
        id: w.id,
        label: "",
        name: w.name,
        src: w.url,
        builtin: false
      }));
      const all = [...WALLPAPERS, ...uploaded].filter((w) => !hidden.has(w.id));
      // 全删光时兜底留一张：否则页面背景会变成纯色，用户也没有可切换的选项
      return all.length ? all : [WALLPAPERS[0]!];
    },
    /** 被删除的内置壁纸数量（>0 时管理端显示「恢复内置壁纸」） */
    hiddenBuiltinCount(state): number {
      const hidden = new Set(state.config.wallpaperHidden ?? []);
      return WALLPAPERS.filter((w) => hidden.has(w.id)).length;
    },
    /** 禁用页面路径列表 */
    disabledPages(state): string[] {
      return state.config.pages?.disabled ?? [];
    }
  },
  actions: {
    async fetch(force = false) {
      if (this.loaded && !force) return;
      try {
        const data = await request<SiteConfig>({ url: "/site/config", method: "get" });
        this.config = {
          wallpapers: data?.wallpapers ?? {},
          wallpaperLib: Array.isArray(data?.wallpaperLib) ? data.wallpaperLib : [],
          wallpaperHidden: Array.isArray(data?.wallpaperHidden) ? data.wallpaperHidden : [],
          menus: data?.menus ?? {},
          pages: data?.pages ?? {}
        };
        this.loaded = true;
      } catch {
        // 配置接口失败不阻塞应用：全部回退内置默认
        this.config = { wallpapers: {}, wallpaperLib: [], wallpaperHidden: [], menus: {}, pages: {} };
        this.loaded = true;
      }
    },
    /** 壁纸 id → 图片地址（自动回退默认壁纸，兼容被删除的上传壁纸） */
    wallpaperSrcOf(id: string | null | undefined): string {
      return wallpaperSrc(id, this.wallpaperOptions);
    },
    /** 某端最终菜单：过滤隐藏项 + 联动页面开关（禁用页面入口自动消失） */
    menusFor(portal: Portal): MenuDef[] {
      const disabled = this.config.pages?.disabled ?? [];
      const isOff = (path: string) => disabled.some((p) => path === p || path.startsWith(`${p}/`));
      const override = this.config.menus?.[portal];
      if (Array.isArray(override) && override.length) {
        return override
          .filter((m) => m.visible !== false && m.path && !isOff(m.path))
          .map(normalize);
      }
      return DEFAULT_MENUS[portal].filter((m) => !isOff(m.path));
    },
    /** 分组渲染结构（label 按注册顺序；自定义组追加在后） */
    menuGroupsFor(portal: Portal) {
      const items = this.menusFor(portal);
      const order = defaultGroupOrder(portal);
      const groups = new Map<string, MenuDef[]>();
      for (const item of items) {
        if (!groups.has(item.group)) groups.set(item.group, []);
        groups.get(item.group)!.push(item);
      }
      const keys = [...groups.keys()].sort((a, b) => {
        const ia = order.indexOf(a); const ib = order.indexOf(b);
        return (ia === -1 ? 999 : ia) - (ib === -1 ? 999 : ib);
      });
      return keys.map((label) => ({ label, items: groups.get(label)! }));
    },
    /** 页面是否被禁用：精确或前缀（/jobs 拦住 /jobs/123） */
    isPageDisabled(path: string): boolean {
      return this.disabledPages.some((p) => path === p || path.startsWith(`${p}/`));
    },
    /** 页面注册表（管理端「网站管理」用） */
    pageRegistry() {
      return PAGE_REGISTRY;
    }
  }
});
