import { createI18n } from "vue-i18n";

import zh from "./modules/zh";
import en from "./modules/en";
import ja from "./modules/ja";
import { getBrowserLang } from "@/utils/lang.ts";

const i18n = createI18n({
  allowComposition: true,
  legacy: false,
  locale: getBrowserLang(),
  messages: {
    zh,
    en,
    ja
  }
});

export default i18n;