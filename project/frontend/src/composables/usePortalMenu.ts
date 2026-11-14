/** 三端侧栏菜单统一入口：从站点配置读取菜单（含排序/显隐/自定义项），
 *  并联动页面开关（禁用页面自动从菜单消失）。
 */
import { computed, markRaw } from "vue";
import { useSiteStore } from "@/stores/modules/site.ts";
import { iconComponent, MENU_ICONS, type Portal } from "@/config/menus.ts";

export function usePortalMenu(portal: Portal) {
  const siteStore = useSiteStore();
  // 菜单依赖站点配置；失败时内部回退内置注册表，不阻塞布局渲染
  void siteStore.fetch();

  const menuGroups = computed(() =>
    siteStore.menuGroupsFor(portal).map((group) => ({
      label: group.label,
      items: group.items.map((item) => ({
        path: item.path,
        title: item.title,
        icon: markRaw(iconComponent(item.icon) ?? MENU_ICONS.Opportunity)
      }))
    }))
  );

  return { menuGroups };
}
