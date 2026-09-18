import { OperationMutation } from "../../backend/useToDoRailway";

import { t } from "i18next";
import i18n from "../../i18n";
import { useState } from "react";
import { TemplateTrainPath } from "./TemplateTrainPath";
import { Schedule } from "./Schedule";
import { Home } from "./Home";
import { BottomNavBar } from "../../components/BottomNavBar";
import { AnimatePresence, motion } from "motion/react";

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

  const navBarButtonStyle =
    "w-full rounded-md p-2 text-center font-bold transition-colors";

  const pageAnimationProps = {
    initial: { opacity: 0 },
    animate: { opacity: 1 },
    exit: { opacity: 0 },
    transition: { duration: 0.2 },
  };

  return (
    <article className="pb-20">
      <h1 className="sr-only">{t("mainMenu.pageTitle")}</h1>
      <button onClick={toggleLanguage}>
        {i18n.language === "ja" ? "Switch to dev" : "Switch to ja"}
      </button>
      <BottomNavBar>
        <div className="flex h-10 w-full flex-row items-center justify-around gap-4 overflow-hidden">
          <button
            onClick={() => setCurrentMenu("home")}
            className={`${currentMenu === "home" ? "bg-sky-500/50" : "text-white/50"} ${navBarButtonStyle}`}
          >
            {t("mainMenu.home.pageTitle")}
          </button>
          <button
            onClick={() => setCurrentMenu("schedule")}
            className={`${currentMenu === "schedule" ? "bg-sky-500/50" : "text-white/50"} ${navBarButtonStyle}`}
          >
            {t("mainMenu.schedule.pageTitle")}
          </button>
          <button
            onClick={() => setCurrentMenu("templateTrainPaths")}
            className={`${currentMenu === "templateTrainPaths" ? "bg-sky-500/50" : "text-white/50"} ${navBarButtonStyle}`}
          >
            {t("mainMenu.templateTrainPaths.pageTitle")}
          </button>
        </div>
      </BottomNavBar>
      <AnimatePresence mode="wait">
        {currentMenu === "home" && (
          <motion.div {...pageAnimationProps} key={"home"}>
            <Home mutation={mutation} />
          </motion.div>
        )}
        {currentMenu === "schedule" && (
          <motion.div {...pageAnimationProps} key={"schedule"}>
            <Schedule mutation={mutation} />
          </motion.div>
        )}
        {currentMenu === "templateTrainPaths" && (
          <motion.div {...pageAnimationProps} key={"templateTrainPaths"}>
            <TemplateTrainPath mutation={mutation} />
          </motion.div>
        )}
      </AnimatePresence>
    </article>
  );
}
