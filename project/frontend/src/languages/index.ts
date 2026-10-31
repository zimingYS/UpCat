import { createI18n } from "vue-i18n";

import zh from "./modules/zh";
import en from "./modules/en";

/**
 * @description 安全获取浏览器语言
 */
const getSafeBrowserLang = (): string => {
  try {
    if (typeof window === 'undefined' || typeof navigator === 'undefined') {
      return 'en';
    }
    const browserLang = navigator.language || (navigator as any).browserLanguage;
    if (!browserLang) return 'en';
    const lang = browserLang.toLowerCase().split('-')[0];
    return ["zh", "cn"].includes(lang) ? "zh" : "en";
  } catch (error) {
    console.error("Error detecting browser language:", error);
    return 'en';
  }
};

const i18n = createI18n({
  allowComposition: true,
  legacy: false,
  locale: getSafeBrowserLang(),
  messages: {
    zh,
    en
  }
});

export default i18n;