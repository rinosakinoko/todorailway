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
import ScheduleMain from "./main";
import ScheduleHeader from "./header";
import {
  initScheduleEditInfoStore,
  resetScheduleEditInfoStore,
  updateScheduleEditInfoStore,
} from "./infoStore";
import { useCallback, useEffect } from "react";

import { DeepReadonly } from "../../../utils/customUtilityTypes";

import { EditNavBar } from "../components/EditNavBar";
import { t } from "i18next";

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

  const finalizeDisabled = !(view.warnings.length === 0);
  return (
    <>
      {/*articleのpbはnavの高さ分だけ確保*/}
      <article className="flex flex-col items-center gap-3 p-1 pb-20">
        <h1 className="sr-only">{t("edit.schedule.pageTitle")}</h1>
        <EditNavBar
          finalizeDisabled={finalizeDisabled}
          close={async () => {
            await mutation.mutateAsync({ kind: "close" });
          }}
          finalize={async () => {
            await mutation.mutateAsync({ kind: "finalize" });
          }}
          notReEditable
        />
        <ScheduleHeader />
        <ScheduleMain />
      </article>
    </>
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
