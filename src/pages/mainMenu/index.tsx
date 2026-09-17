import { OperationMutation } from "../../backend/useToDoRailway";

import { t } from "i18next";
import i18n from "../../i18n";
import { useState } from "react";
import { TemplateTrainPath } from "./TemplateTrainPath";
import { Schedule } from "./Schedule";
import { Home } from "./Home";

export default function MainMenu({
  mutation,
}: {
  mutation: OperationMutation;
}) {
  const toggleLanguage = () => {
    const newLang = i18n.language === "ja" ? "dev" : "ja";
    i18n.changeLanguage(newLang);
  };
  const [currentMenu, setCurrentMenu] = useState<
    "home" | "schedule" | "templateTrainPaths"
  >("home");
  return (
    <article>
      <h1 className="sr-only">{t("mainMenu.pageTitle")}</h1>
      <button onClick={toggleLanguage}>
        {i18n.language === "ja" ? "Switch to dev" : "Switch to ja"}
      </button>
      <nav>
        <button
          onClick={() => setCurrentMenu("home")}
          className={currentMenu === "home" ? "active" : ""}
        >
          {t("mainMenu.home")}
        </button>

        <button
          onClick={() => setCurrentMenu("schedule")}
          className={currentMenu === "schedule" ? "active" : ""}
        >
          {t("mainMenu.schedule")}
        </button>
        <button
          onClick={() => setCurrentMenu("templateTrainPaths")}
          className={currentMenu === "templateTrainPaths" ? "active" : ""}
        >
          {t("mainMenu.templateTrainPaths")}
        </button>
      </nav>
      {currentMenu === "home" && <Home mutation={mutation} />}
      {currentMenu === "schedule" && <Schedule mutation={mutation} />}
      {currentMenu === "templateTrainPaths" && (
        <TemplateTrainPath mutation={mutation} />
      )}
    </article>
  );
}
