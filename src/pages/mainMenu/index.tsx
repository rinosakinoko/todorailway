import { OperationMutation } from "../../backend/useToDoRailway";

import { t } from "i18next";

import { useState } from "react";
import { TemplateTrainPath } from "./TemplateTrainPath";
import { Schedule } from "./Schedule";
import { Home } from "./Home";
import { BottomNavBar } from "../../components/BottomNavBar";
import { AnimatePresence, motion } from "motion/react";
import { Information } from "./information";
import { Settings } from "./Settings";
import {
  CalendarCheck,
  HomeIcon,
  Info,
  SettingsIcon,
  TrainFront,
} from "lucide-react";

export default function MainMenu({
  mutation,
}: {
  mutation: OperationMutation;
}) {
  const [currentMenu, setCurrentMenu] = useState<
    "home" | "schedule" | "templateTrainPaths" | "information" | "settings"
  >("home");

  const navBarButtonStyle =
    "w-full rounded-md p-2 text-center  transition-colors";
  const desktopNavBarButtonStyle =
    "w-full text-left  py-2 pl-5 rounded-md  transition-colors";

  const pageAnimationProps = {
    initial: { opacity: 0 },
    animate: { opacity: 1 },
    exit: { opacity: 0 },
    transition: { duration: 0.2 },
  };

  return (
    <article className="h-screen pb-20 md:pb-0">
      <h1 className="sr-only">{t("mainMenu.pageTitle")}</h1>

      <div className="md:hidden">
        <BottomNavBar>
          <div className="flex h-10 w-full flex-row items-center justify-around gap-4 overflow-hidden font-bold">
            <button
              onClick={() => setCurrentMenu("home")}
              className={`${currentMenu === "home" ? "bg-sky-500/50" : "text-white/50"} ${navBarButtonStyle} flex items-center justify-center`}
            >
              <HomeIcon />
            </button>
            <button
              onClick={() => setCurrentMenu("schedule")}
              className={`${currentMenu === "schedule" ? "bg-sky-500/50" : "text-white/50"} ${navBarButtonStyle} flex items-center justify-center`}
            >
              <CalendarCheck />
            </button>
            <button
              onClick={() => setCurrentMenu("templateTrainPaths")}
              className={`${currentMenu === "templateTrainPaths" ? "bg-sky-500/50" : "text-white/50"} ${navBarButtonStyle} flex items-center justify-center`}
            >
              <TrainFront />
            </button>
            <button
              onClick={() => setCurrentMenu("settings")}
              className={`${currentMenu === "settings" ? "bg-sky-500/50" : "text-white/50"} ${navBarButtonStyle} flex items-center justify-center`}
            >
              <SettingsIcon />
            </button>
            <button
              onClick={() => setCurrentMenu("information")}
              className={`${currentMenu === "information" ? "bg-sky-500/50" : "text-white/50"} ${navBarButtonStyle} flex items-center justify-center`}
            >
              <Info />
            </button>
          </div>
        </BottomNavBar>
      </div>
      <div className="top-0 left-0 z-50 hidden h-screen w-40 flex-col items-center justify-start gap-4 border-r-2 border-gray-700 py-5 md:fixed md:flex">
        <nav className="flex h-10 w-full flex-col items-center justify-start">
          <button
            onClick={() => setCurrentMenu("home")}
            className={`${currentMenu === "home" ? "bg-gray-500/50" : "text-white/50"} ${desktopNavBarButtonStyle}`}
          >
            {t("mainMenu.home.pageTitle")}
          </button>
          <button
            onClick={() => setCurrentMenu("schedule")}
            className={`${currentMenu === "schedule" ? "bg-gray-500/50" : "text-white/50"} ${desktopNavBarButtonStyle}`}
          >
            {t("mainMenu.schedule.pageTitle")}
          </button>
          <button
            onClick={() => setCurrentMenu("templateTrainPaths")}
            className={`${currentMenu === "templateTrainPaths" ? "bg-gray-500/50" : "text-white/50"} ${desktopNavBarButtonStyle}`}
          >
            {t("mainMenu.templateTrainPaths.pageTitle")}
          </button>
          <button
            onClick={() => setCurrentMenu("settings")}
            className={`${currentMenu === "settings" ? "bg-gray-500/50" : "text-white/50"} ${desktopNavBarButtonStyle}`}
          >
            {t("mainMenu.settings.pageTitle")}
          </button>
          <button
            onClick={() => setCurrentMenu("information")}
            className={`${currentMenu === "information" ? "bg-gray-500/50" : "text-white/50"} ${desktopNavBarButtonStyle}`}
          >
            {t("mainMenu.information.pageTitle")}
          </button>
        </nav>
      </div>
      <div className="flex h-full shrink-0 items-center justify-center *:w-full md:pl-40">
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
          {currentMenu === "settings" && (
            <motion.div {...pageAnimationProps} key={"settings"}>
              <Settings />
            </motion.div>
          )}
          {currentMenu === "information" && (
            <motion.div {...pageAnimationProps} key={"information"}>
              <Information />
            </motion.div>
          )}
        </AnimatePresence>
      </div>
    </article>
  );
}
