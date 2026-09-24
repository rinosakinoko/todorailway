import { t } from "i18next";

export function Settings() {
  // const toggleLanguage = () => {
  //   const newLang = i18n.language === "ja" ? "dev" : "ja";
  //   i18n.changeLanguage(newLang);
  // };
  return (
    <article className="flex h-full w-full flex-col items-center justify-center gap-5 p-3">
      <div className="">
        <h3 className="font-bold text-white/70">
          {t("implementationInProgress")}
        </h3>
      </div>
      {/* <button onClick={toggleLanguage}>
        {i18n.language === "ja" ? "Switch to dev" : "Switch to ja"}
      </button> */}
    </article>
  );
}
