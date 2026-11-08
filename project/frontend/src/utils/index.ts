import i18n from '@/languages/index.ts';

export { getBrowserLang } from '@/utils/lang.ts';

/**
 * @description i18n语言切换菜单标题
 */
export const getMenuLanguage = (title: string): string => {
  if (!title) return '';
  return title.startsWith('menu.') ? i18n.global.t(title) : title;
};