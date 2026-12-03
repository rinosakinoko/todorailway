import { OperationMutation } from "../../backend/useToDoRailway";

import { t } from "i18next";

import { useCallback, useState } from "react";
import { TemplateTrainPath } from "./TemplateTrainPath";
import { Schedule } from "./Schedule";

import { Information } from "./information";
import {
  LocalDateStrToDisplayString,
  splitLocalDateTime,
  toLocalDateTimeString,
  useNow,
} from "../../utils/time";
import { UtcString } from "../../bindings/contracts";
import { ViewActivity } from "./ViewActivity";

export default function MainMenu({
  mutation,
}: {
  mutation: OperationMutation;
}) {
  type MenuType =
    | "schedule"
    | "templateTrainPaths"
    | "viewActivity"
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

  return (
    <article className="flex flex-row">
      <header className="fixed top-0 left-0 flex h-screen w-50 min-w-50 flex-col justify-between bg-mist-800 px-4 py-8">
        <h1 className="sr-only">{t("mainMenu.pageTitle")}</h1>

        <nav className="flex flex-col items-start justify-center gap-2">
          <button {...navButtonProps("schedule")}>スケジュール</button>
          <button {...navButtonProps("templateTrainPaths")}>
            テンプレート
          </button>
          <button {...navButtonProps("viewActivity")}>記録を見る</button>
          <button {...navButtonProps("information")}>情報</button>
        </nav>

        <div className="">
          <p>
            <span className="sr-only">現在の日付: </span>
            <CurrentDate />
          </p>
          <p className="text-5xl font-bold">
            <span className="sr-only">現在の時刻: </span>
            <CurrentTime />
          </p>
        </div>
      </header>

      <div className="ml-50 h-full w-full">
        {currentMenu === "schedule" && <Schedule mutation={mutation} />}
        {currentMenu === "templateTrainPaths" && (
          <TemplateTrainPath mutation={mutation} />
        )}
        {currentMenu === "viewActivity" && <ViewActivity />}
        {currentMenu === "information" && <Information />}
      </div>
    </article>
  );
}

function CurrentDate() {
  const now = useNow();
  const date = splitLocalDateTime(
    toLocalDateTimeString(now.toString() as UtcString),
  )[0];
  return <span>{LocalDateStrToDisplayString(date)}</span>;
}

function CurrentTime() {
  const now = useNow();

  const time = splitLocalDateTime(
    toLocalDateTimeString(now.toString() as UtcString),
  )[1];

  return <span>{time}</span>;
}
