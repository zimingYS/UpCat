/**
 * 浏览器默认语言探测。
 *
 * 无依赖叶子模块：`utils/index.ts` 与 `languages/index.ts`（i18n 装配）共用，
 * 避免 utils → languages → utils 循环导入。
 *
 * 规则：取 `navigator.language` 主标签（`-` 前段，小写）；
 * zh/cn → "zh"，ja → "ja"，其余 → "en"；环境异常时兜底 "en"。
 */
export const getBrowserLang = (): string => {
  try {
    if (typeof window === "undefined" || typeof navigator === "undefined") {
      return "en";
    }
    const browserLang =
      navigator.language || (navigator as { browserLanguage?: string }).browserLanguage;
    if (!browserLang) return "en";
    const lang = browserLang.toLowerCase().split("-")[0];
    if (lang === "zh" || lang === "cn") return "zh";
    if (lang === "ja") return "ja";
    return "en";
  } catch (error) {
    console.error("Error detecting browser language:", error);
    return "en";
  }
};
