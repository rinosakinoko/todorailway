import { t } from "i18next";
import { OperationMutation } from "../../../backend/useToDoRailway";

import { NewScheduleButton } from "./NewScheduleButton";
import { ScheduleListDisplay } from "./ScheduleListDisplay";
import { PageWithDrawer } from "../../../components/PageWithDrawer";

export function Schedule({ mutation }: { mutation: OperationMutation }) {
  return (
    <PageWithDrawer>
      {(ctrls) => (
        <article className="flex h-full w-full flex-col items-center justify-center gap-8 p-8">
          <h2 className="sr-only">{t("mainMenu.schedule.pageTitle")}</h2>

          <ScheduleListDisplay drawerControls={ctrls} />
          {ctrls.isOpen || <NewScheduleButton mutation={mutation} />}
        </article>
      )}
    </PageWithDrawer>
  );
}
