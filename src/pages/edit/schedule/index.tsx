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
import GlassCard from "../../../components/GlassCard";
import WithTip from "../../../components/WithTip";
import { ArrowLeft, Rocket } from "lucide-react";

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
      <section className="flex flex-col gap-3 p-1 pb-10">
        <nav className="[padding-bottom: env(safe-area-inset-bottom)] fixed bottom-0 z-100 w-full px-5 py-3">
          <GlassCard
            className="flex flex-row items-center justify-around gap-5 p-2"
            radius={10}
          >
            <WithTip description={t("edit.schedule.close")}>
              <button
                onClick={() => {
                  mutation.mutate({ kind: "close" });
                }}
              >
                <ArrowLeft />
              </button>
            </WithTip>
            <WithTip description={t("edit.schedule.finalize")}>
              <button
                disabled={finalizeDisabled}
                onClick={async () => {
                  try {
                    await mutation.mutateAsync({ kind: "finalize" });
                    toastSuccess("");
                  } catch (error) {
                    toastSuccess("Error : " + String(error));
                  }
                }}
              >
                <Rocket
                  className={`${finalizeDisabled ? "text-gray-500/50" : "text-cyan-500"}`}
                />
              </button>
            </WithTip>
          </GlassCard>
        </nav>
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
