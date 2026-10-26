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
import { useCallback, useEffect, useState } from "react";
import { DeepReadonly } from "../../../utils/customUtilityTypes";
import { t } from "i18next";
import { PageWithDrawer } from "../../../components/PageWithDrawer";
import ScheduleMainSection from "./ScheduleMainSection";

export type ScheduleEditPage = "trainPathOrSpaceTime" | "task";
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
    [mutation],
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

  const [page, setPage] = useState<ScheduleEditPage>("trainPathOrSpaceTime");

  return (
    <article className="flex flex-row">
      <header className="relative w-100 min-w-70">
        <div className="sticky top-0 left-0 h-screen w-full">
          <h2 className="sr-only">{t("edit.schedule.pageTitle")}</h2>
          <ScheduleHeaderContent
            mutation={mutation}
            setPage={setPage}
            page={page}
          />
        </div>
      </header>
      <div className="h-full w-full">
        <PageWithDrawer>
          {(ctrls) => (
            <article className="flex h-full w-full flex-col items-center justify-center gap-8 p-8">
              <ScheduleMainSection drawerControls={ctrls} page={page} />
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
> = (_command: F, _option?: MutationCustomizeOptions) => Promise<void>;

export function warningsIncludes<W extends { kind: string }>(
  warnings: DeepReadonly<W[]>,
  kind: W["kind"],
): boolean {
  return warnings.some((w) => w.kind === kind);
}
