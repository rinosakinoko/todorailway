import { OperationMutation } from "../../backend/useToDoRailway";

import { t } from "i18next";

import { useCallback, useState } from "react";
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
import { PageWithDrawer } from "./PageWithDrawer";

export default function MainMenu({
  mutation,
}: {
  mutation: OperationMutation;
}) {
  type MenuType =
    | "schedule"
    | "templateTrainPaths"
    | "information"
    | "settings";
  const [currentMenu, setCurrentMenu] = useState<MenuType>("schedule");
  const navButtonProps = useCallback(
    (menu: MenuType) => {
      const style = `w-full rounded-md px-4 py-2 text-left transition-all ${currentMenu === menu ? "bg-sky-600 font-bold text-white" : "text-white/50 hover:bg-mist-700"}`;
      return {
        className: style,
        onClick: () => setCurrentMenu(menu),
      };
    },
    [currentMenu],
  );
  const [headerHidden, setHeaderHidden] = useState(false);

  const pageAnimationProps = {
    initial: { x: -40, opacity: 0 },
    animate: { x: 0, opacity: 1 },
    exit: { x: -40, opacity: 0 },
    transition: { duration: 0.2 },
  };

  return (
    <article className="flex flex-row">
      <AnimatePresence mode="wait">
        {headerHidden || (
          <motion.header
            {...pageAnimationProps}
            className="sticky top-0 left-0 flex h-screen max-w-1/4 min-w-50 flex-col justify-between bg-mist-800 px-4 py-8"
          >
            <h1 className="sr-only">{t("mainMenu.pageTitle")}</h1>

            <nav className="flex flex-col items-start justify-center gap-2">
              <button {...navButtonProps("schedule")}>スケジュール</button>
              <button {...navButtonProps("templateTrainPaths")}>
                テンプレート
              </button>
              <button {...navButtonProps("settings")}>設定</button>
              <button {...navButtonProps("information")}>情報</button>
            </nav>

            <div className="">
              <p>
                <span className="sr-only">現在の日付: </span>2026年10月12日
              </p>
              <p className="text-5xl font-bold">
                <span className="sr-only">現在の時刻: </span>12:00
              </p>
            </div>
          </motion.header>
        )}
      </AnimatePresence>
      <PageWithDrawer
        drawerContent={<div>Drawer Content</div>}
        mainContent={(openDrawer) => (
          <div>
            <button onClick={openDrawer}>Open Drawer</button>Main Content
          </div>
        )}
      />
    </article>
  );
}
