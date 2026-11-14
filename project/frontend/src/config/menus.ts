/** 三端默认菜单注册表 + 图标映射（网站管理模块的数据基线）。
 *
 * 管理端「网站管理」保存的菜单配置是完整数组（每端一份），有配置时完全取代本表；
 * 无配置时回退到本表渲染 —— 这样新增内置菜单只改代码，老配置不丢新项。
 * key 规则：内置项 `<portal>:<path>`；管理端删除内置项后仍可在此找回（恢复默认）。
 */
import { markRaw, type Component } from "vue";
import {
  Opportunity, HomeFilled, School, Calendar, Briefcase, Document, Promotion,
  ChatDotRound, DataAnalysis, TrendCharts, Notification, ChatLineRound, User,
  UserFilled, OfficeBuilding, Tickets, Reading, Avatar, PriceTag, Files,
  Monitor, Setting, Tools
} from "@element-plus/icons-vue";

export type Portal = "student" | "teacher" | "admin";

export interface MenuDef {
  /** 稳定 key（内置项不可变；自定义项由管理端生成） */
  key: string;
  path: string;
  /** i18n key（内置项）或字面标题（自定义项） */
  title: string;
  icon: string;
  /** 分组 i18n key（内置项）；自定义项可复用内置组或自填字面文本 */
  group: string;
  /** 内置项标记：区分可恢复默认与纯自定义 */
  builtin?: boolean;
}

/** 图标名 → 组件（菜单渲染与图标选择器共用） */
export const MENU_ICONS: Record<string, Component> = {
  Opportunity, HomeFilled, School, Calendar, Briefcase, Document, Promotion,
  ChatDotRound, DataAnalysis, TrendCharts, Notification, ChatLineRound, User,
  UserFilled, OfficeBuilding, Tickets, Reading, Avatar, PriceTag, Files,
  Monitor, Setting, Tools
};

/** 兜底图标：未知图标名时使用（保证 markRaw 入参非空） */
const FALLBACK_ICON: Component = Opportunity;

export const iconComponent = (name: string | undefined): Component =>
  (name ? MENU_ICONS[name] : undefined) ?? FALLBACK_ICON;

/** 学生端默认菜单 */
const STUDENT: MenuDef[] = [
  { key: "student:/ai", path: "/ai", title: "menu.portal.side.product", icon: "Opportunity", group: "menu.portal.side.brand", builtin: true },
  { key: "student:/home", path: "/home", title: "menu.portal.side.board", icon: "HomeFilled", group: "menu.portal.side.study", builtin: true },
  { key: "student:/schools", path: "/schools", title: "menu.portal.side.schools", icon: "School", group: "menu.portal.side.study", builtin: true },
  { key: "student:/plan", path: "/plan", title: "menu.portal.side.plan", icon: "Calendar", group: "menu.portal.side.study", builtin: true },
  { key: "student:/jobs", path: "/jobs", title: "menu.portal.side.jobs", icon: "Briefcase", group: "menu.portal.side.study", builtin: true },
  { key: "student:/resume", path: "/resume", title: "menu.portal.side.resume", icon: "Document", group: "menu.portal.side.study", builtin: true },
  { key: "student:/applications", path: "/applications", title: "menu.portal.side.progress", icon: "Promotion", group: "menu.portal.side.study", builtin: true },
  { key: "student:/interview", path: "/interview", title: "menu.portal.side.interview", icon: "ChatDotRound", group: "menu.portal.side.study", builtin: true },
  { key: "student:/assessment", path: "/assessment", title: "menu.portal.side.test", icon: "DataAnalysis", group: "menu.portal.side.assess", builtin: true },
  { key: "student:/direction", path: "/direction", title: "menu.portal.side.direction", icon: "TrendCharts", group: "menu.portal.side.assess", builtin: true },
  { key: "student:/news", path: "/news", title: "menu.portal.side.newsCenter", icon: "Notification", group: "menu.portal.side.news", builtin: true },
  { key: "student:/consult", path: "/consult", title: "menu.portal.side.consult", icon: "ChatLineRound", group: "menu.portal.side.news", builtin: true },
  { key: "student:/profile", path: "/profile", title: "menu.portal.side.profile", icon: "User", group: "menu.portal.side.account", builtin: true }
];

/** 教师端默认菜单 */
const TEACHER: MenuDef[] = [
  { key: "teacher:/teacher/board", path: "/teacher/board", title: "menu.teacher.side.board", icon: "HomeFilled", group: "menu.teacher.side.work", builtin: true },
  { key: "teacher:/teacher/students", path: "/teacher/students", title: "menu.teacher.side.students", icon: "User", group: "menu.teacher.side.work", builtin: true },
  { key: "teacher:/teacher/reports", path: "/teacher/reports", title: "menu.teacher.side.reports", icon: "TrendCharts", group: "menu.teacher.side.work", builtin: true },
  { key: "teacher:/teacher/jobs", path: "/teacher/jobs", title: "menu.teacher.side.jobs", icon: "OfficeBuilding", group: "menu.teacher.side.service", builtin: true },
  { key: "teacher:/teacher/applications", path: "/teacher/applications", title: "menu.teacher.side.applications", icon: "Tickets", group: "menu.teacher.side.service", builtin: true },
  { key: "teacher:/teacher/resumes", path: "/teacher/resumes", title: "menu.teacher.side.resumes", icon: "Document", group: "menu.teacher.side.service", builtin: true },
  { key: "teacher:/teacher/articles", path: "/teacher/articles", title: "menu.teacher.side.articles", icon: "Reading", group: "menu.teacher.side.service", builtin: true },
  { key: "teacher:/teacher/chat", path: "/teacher/chat", title: "menu.teacher.side.chat", icon: "ChatDotRound", group: "menu.teacher.side.account", builtin: true },
  { key: "teacher:/teacher/profile", path: "/teacher/profile", title: "menu.teacher.side.profile", icon: "Avatar", group: "menu.teacher.side.account", builtin: true }
];

/** 管理端默认菜单 */
const ADMIN: MenuDef[] = [
  { key: "admin:/admin/dashboard", path: "/admin/dashboard", title: "menu.admin.side.dashboard", icon: "HomeFilled", group: "", builtin: true },
  { key: "admin:/admin/users", path: "/admin/users", title: "menu.admin.side.users", icon: "User", group: "", builtin: true },
  { key: "admin:/admin/students", path: "/admin/students", title: "menu.admin.side.students", icon: "UserFilled", group: "", builtin: true },
  { key: "admin:/admin/jobs", path: "/admin/jobs", title: "menu.admin.side.jobs", icon: "OfficeBuilding", group: "", builtin: true },
  { key: "admin:/admin/resumes", path: "/admin/resumes", title: "menu.admin.side.resumes", icon: "Document", group: "", builtin: true },
  { key: "admin:/admin/reports", path: "/admin/reports", title: "menu.admin.side.reports", icon: "TrendCharts", group: "", builtin: true },
  { key: "admin:/admin/schools", path: "/admin/schools", title: "menu.admin.side.schools", icon: "School", group: "", builtin: true },
  { key: "admin:/admin/tags", path: "/admin/tags", title: "menu.admin.side.tags", icon: "PriceTag", group: "", builtin: true },
  { key: "admin:/admin/knowledge", path: "/admin/knowledge", title: "menu.admin.side.knowledge", icon: "Files", group: "", builtin: true },
  { key: "admin:/admin/articles", path: "/admin/articles", title: "menu.admin.side.articles", icon: "Reading", group: "", builtin: true },
  { key: "admin:/admin/monitor", path: "/admin/monitor", title: "menu.admin.side.monitor", icon: "Monitor", group: "", builtin: true },
  { key: "admin:/admin/settings", path: "/admin/settings", title: "menu.admin.side.settings", icon: "Setting", group: "", builtin: true },
  { key: "admin:/admin/site", path: "/admin/site", title: "menu.admin.side.site", icon: "Tools", group: "", builtin: true }
];

export const DEFAULT_MENUS: Record<Portal, MenuDef[]> = {
  student: STUDENT,
  teacher: TEACHER,
  admin: ADMIN
};

/** 分组顺序（按 group key 首次出现顺序渲染，管理端可在面板里整组排序） */
export const defaultGroupOrder = (portal: Portal): string[] => {
  const seen: string[] = [];
  for (const item of DEFAULT_MENUS[portal]) {
    if (!seen.includes(item.group)) seen.push(item.group);
  }
  return seen;
};

/** 页面开关注册表：三端内置菜单路径并集（详情子路由随父级开关） */
export const PAGE_REGISTRY: { path: string; portal: Portal; title: string }[] = [
  ...STUDENT.map((m) => ({ path: m.path, portal: "student" as const, title: m.title })),
  ...TEACHER.map((m) => ({ path: m.path, portal: "teacher" as const, title: m.title })),
  ...ADMIN.filter((m) => m.path !== "/admin/site").map((m) => ({ path: m.path, portal: "admin" as const, title: m.title }))
];
