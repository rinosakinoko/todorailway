import { t } from "i18next";
import { OperationMutation } from "../../../backend/useToDoRailway";

import { NewScheduleButton } from "./NewScheduleButton";
import { ScheduleListDisplay } from "./ScheduleListDisplay";
import { PageWithDrawer } from "../../../components/PageWithDrawer";
import { useDraftScheduleList, useScheduleList } from "../../../backend";

export function Schedule({ mutation }: { mutation: OperationMutation }) {
  const { item: list, refetch: refetchSchedule } = useScheduleList();
  const { item: draftList, refetch: refetchDraft } = useDraftScheduleList();
  const refetch = async () => {
    await refetchSchedule();
    await refetchDraft();
  };

  if (list === "loading" || draftList === "loading") return <p>Loading...</p>;
  if (list === "error" || draftList === "error")
    return <p>Error loading schedule list.</p>;

  return (
    <PageWithDrawer>
      {(ctrls) => (
        <article className="flex h-full w-full flex-col items-center justify-center gap-8 p-8">
          <h2 className="sr-only">{t("mainMenu.schedule.pageTitle")}</h2>

          <ScheduleListDisplay
            drawerControls={ctrls}
            draftList={draftList}
            list={list}
            refetch={refetch}
          />
          {ctrls.isOpen || (
            <NewScheduleButton
              isEmpty={
                [...list.schedules, ...draftList.draftSchedules].length === 0
              }
              mutation={mutation}
            />
          )}
        </article>
      )}
    </PageWithDrawer>
  );
}
