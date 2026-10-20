import { ScheduleEditInfo } from "..";
import { EditMutation } from "../../../backend/useToDoRailway";
import {
  EditCommandForm,
  OperationInfo,
  ScheduleEditCommandForm,
  TaskEditCommandForm,
  TimelineElementEditCommandForm,
  TrainPathEditCommandForm,
} from "../../../bindings/contracts";
import { useMutation } from "@tanstack/react-query";
import ScheduleHeaderContent from "./ScheduleHeaderContent";
import {
  initScheduleEditInfoStore,
  resetScheduleEditInfoStore,
  updateScheduleEditInfoStore,
} from "./infoStore";
import { useCallback, useEffect } from "react";
import { DeepReadonly } from "../../../utils/customUtilityTypes";
import { t } from "i18next";
import { PageWithDrawer } from "../../../components/PageWithDrawer";
import ScheduleMainSection from "./main";

export default function Schedule({
  view,
  mutation,
}: {
  view: ScheduleEditInfo;
  mutation: EditMutation;
}) {
  const mutateSchedule: Mutator<ScheduleEditCommandForm> = useCallback(
    async (
      command: ScheduleEditCommandForm,
      option?: MutationCustomizeOptions,
    ) => {
      // 学習メモ：mutateAsyncを使うことで、mutateの完了を待つことができるようになります。
      await mutation.mutateAsync({ kind: "schedule", detail: command }, option);
    },
    [mutation.mutateAsync],
  );

  initScheduleEditInfoStore(view, mutateSchedule);
  useEffect(() => {
    updateScheduleEditInfoStore(view, mutateSchedule);
  }, [view, mutateSchedule]);
  useEffect(() => {
    // アンマウント時にinfoStoreをリセットする
    return () => {
      resetScheduleEditInfoStore();
    };
  }, []);

  return (
    <article className="flex flex-row">
      <header className="relative w-100 min-w-70">
        <div className="absolute top-0 left-0 h-screen w-full">
          <h2 className="sr-only">{t("mainMenu.schedule.pageTitle")}</h2>
          <ScheduleHeaderContent mutation={mutation} />
        </div>
      </header>
      <div className="h-full w-full">
        <PageWithDrawer>
          {(ctrls) => (
            <article className="flex flex-col items-center justify-center gap-8 p-8">
              <ScheduleMainSection drawerControls={ctrls} />
            </article>
          )}
        </PageWithDrawer>
      </div>
    </article>
  );
}

export type TrainPathOrSpaceTimeEditView =
  ScheduleEditInfo["view"]["trainPaths"][number];
export type TaskEditView = ScheduleEditInfo["view"]["tasks"][number];
export type MutationCustomizeOptions = Parameters<
  ReturnType<
    typeof useMutation<OperationInfo, unknown, EditCommandForm>
  >["mutate"]
>[1];
export type Mutator<
  F extends
    | ScheduleEditCommandForm
    | TrainPathEditCommandForm
    | TaskEditCommandForm
    | TimelineElementEditCommandForm,
> = (command: F, option?: MutationCustomizeOptions) => Promise<void>;

export function warningsIncludes<W extends { kind: string }>(
  warnings: DeepReadonly<W[]>,
  kind: W["kind"],
): boolean {
  return warnings.some((w) => w.kind === kind);
}
