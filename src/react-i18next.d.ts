import { resources, defaultNS } from "./i18n";
// 学習メモ：旧バージョンでは、"react-i18next"を指定していたけれど、それはラッパーなので大本の"i18next"を指定するのが適切、とのことで仕様変更があったのだ。そのため、"i18next"を指定するように変更した。
declare module "i18next" {
  interface CustomTypeOptions {
    defaultNS: typeof defaultNS;
    resources: typeof resources.dev; // dev.jsonの型を基準にする
  }
}
