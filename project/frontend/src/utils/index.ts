import i18n from '@/languages/index.ts';

/**
 * @description 获取浏览器默认语言
 */
export const getBrowserLang = (): string => {
  if (typeof window !== 'undefined' && typeof navigator !== 'undefined') {
    const browserLang = navigator.language || (navigator as Navigator & { browserLanguage?: string }).browserLanguage;
    const lang = browserLang?.toLowerCase() || '';
    if (["cn", "zh", "zh-cn"].includes(lang)) {
      return "zh";
    }
  }
  return "en";
};

/**
 * @description i18n语言切换菜单标题
 */
export const getMenuLanguage = (title: string): string => {
  if (!title) return '';
  return title.startsWith('menu.') ? i18n.global.t(title) : title;
};