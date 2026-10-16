import { t } from "i18next";
import { OperationMutation } from "../../../backend/useToDoRailway";

import { NewScheduleButton } from "./NewScheduleButton";
import { ScheduleListDisplay } from "./ScheduleListDisplay";
import { PageWithDrawer } from "../PageWithDrawer";

export function Schedule({ mutation }: { mutation: OperationMutation }) {
  return (
    <PageWithDrawer>
      {(ctrls) => (
        <article className="flex flex-col items-center justify-center gap-8 p-8">
          <h2 className="sr-only">{t("mainMenu.schedule.pageTitle")}</h2>

          <ScheduleListDisplay mutation={mutation} drawerControls={ctrls} />
          {ctrls.isOpen || <NewScheduleButton mutation={mutation} />}
        </article>
      )}
    </PageWithDrawer>
  );
}
