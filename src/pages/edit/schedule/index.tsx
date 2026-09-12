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
import ScheduleArticle from "./article";
import ScheduleHeader from "./header";
import {
  initScheduleEditInfoStore,
  resetScheduleEditInfoStore,
  updateScheduleEditInfoStore,
} from "./infoStore";
import { useCallback, useEffect } from "react";
import { t } from "i18next";
import { DeepReadonly } from "../../../utils/customUtilityTypes";
import { toastSuccess } from "../../../utils/toast";
import WithTip from "../../../components/WithTip";
import { ArrowLeft, Rocket } from "lucide-react";
import GuardedButton from "../../../components/GuardedButton";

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
      <nav className="[padding-bottom: env(safe-area-inset-bottom)] fixed bottom-0 z-100 w-full rounded-lg px-5 py-3">
        <div className="flex flex-row items-center justify-around gap-5 rounded-lg border-2 border-gray-600 p-2 backdrop-blur-md">
          <WithTip description={t("edit.schedule.close")}>
            <GuardedButton
              onClick={() => {
                mutation.mutate({ kind: "close" });
              }}
              confirmMessage={
                <span className="text-center">
                  {t("edit.schedule.closeConfirm")}
                  <br />
                  {t("canBeResumed")}
                </span>
              }
              confirmButtonLabel={t("yes")}
              cancelButtonLabel={t("cancel")}
              confirmButtonColor="sky"
            >
              <ArrowLeft />
            </GuardedButton>
          </WithTip>
          <WithTip description={t("edit.schedule.finalize")}>
            <GuardedButton
              disabled={finalizeDisabled}
              onClick={async () => {
                try {
                  await mutation.mutateAsync({ kind: "finalize" });
                  toastSuccess("");
                } catch (error) {
                  toastSuccess("Error : " + String(error));
                }
              }}
              confirmMessage={
                <span className="text-center">
                  {t("edit.schedule.finalizeConfirm")}
                  <br />
                  <span className="font-bold text-red-500">
                    {t("cannotBeUndone")}
                  </span>
                </span>
              }
              confirmButtonLabel={t("yes")}
              cancelButtonLabel={t("cancel")}
              confirmButtonColor="sky"
            >
              <Rocket
                className={`${finalizeDisabled ? "text-gray-500/50" : "text-cyan-500"}`}
              />
            </GuardedButton>
          </WithTip>
        </div>
      </nav>
      {/*sectionのpbはnavの高さ分だけ確保*/}
      <section className="flex flex-col gap-3 p-1 pb-20">
        <ScheduleHeader />
        <ScheduleArticle />
      </section>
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
