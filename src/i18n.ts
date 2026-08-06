import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import LanguageDetector from "i18next-browser-languagedetector";

import ja from "./translate/ja.json";
import dev from "./translate/dev.json";

export const defaultNS = "translation";

export const resources = {
  ja: { translation: ja },
  dev: { translation: dev },
} as const;

i18n
  .use(LanguageDetector)
  .use(initReactI18next)
  .init({
    resources,
    fallbackLng: "ja",
    interpolation: {
      escapeValue: false, // ReactはデフォルトでXSS対策がされているため不要
    },
  });

export default i18n;
