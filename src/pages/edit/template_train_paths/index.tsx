import { TemplateTrainPathEditInfo } from "..";
import { EditMutation } from "../../../backend/useToDoRailway";

import {
  EditCommandForm,
  OperationInfo,
  TemplateTimelineElementEditCommandForm,
  TemplateTrainPathEditCommandForm,
} from "../../../bindings/contracts";

import { useMutation } from "@tanstack/react-query";

import { useCallback, useEffect } from "react";
import { t } from "i18next";
import { DeepReadonly } from "../../../utils/customUtilityTypes";
import { toastSuccess } from "../../../utils/toast";
import GlassCard from "../../../components/GlassCard";
import WithTip from "../../../components/WithTip";
import { ArrowLeft, Rocket } from "lucide-react";
import {
  initTemplateTrainPathEditInfoStore,
  resetTemplateTrainPathEditInfoStore,
  updateTemplateTrainPathEditInfoStore,
} from "./infoStore";
import { TemplateTrainPathHeader } from "./header";
import { TemplateTrainPathArticle } from "./article";

export default function TemplateTrainPath({
  view,
  mutation,
}: {
  view: TemplateTrainPathEditInfo;
  mutation: EditMutation;
}) {
  const mutateTemplateTrainPath: Mutator<TemplateTrainPathEditCommandForm> =
    useCallback(
      async (
        command: TemplateTrainPathEditCommandForm,
        option?: MutationCustomizeOptions,
      ) => {
        // 学習メモ：mutateAsyncを使うことで、mutateの完了を待つことができるようになります。
        await mutation.mutateAsync(
          { kind: "templateTrainPath", detail: command },
          option,
        );
      },
      [mutation.mutateAsync],
    );

  initTemplateTrainPathEditInfoStore(view, mutateTemplateTrainPath);
  useEffect(() => {
    updateTemplateTrainPathEditInfoStore(view, mutateTemplateTrainPath);
  }, [view, mutateTemplateTrainPath]);
  useEffect(() => {
    // アンマウント時にinfoStoreをリセットする
    return () => {
      resetTemplateTrainPathEditInfoStore();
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
            <WithTip description={t("edit.templateTrainPath.close")}>
              <button
                onClick={() => {
                  mutation.mutate({ kind: "close" });
                }}
              >
                <ArrowLeft />
              </button>
            </WithTip>
            <WithTip description={t("edit.templateTrainPath.finalize")}>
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
        <GlassCard className="flex flex-col gap-2 p-5" radius={20}>
          <TemplateTrainPathHeader />
          <TemplateTrainPathArticle />
        </GlassCard>
      </section>
    </>
  );
}

export type MutationCustomizeOptions = Parameters<
  ReturnType<
    typeof useMutation<OperationInfo, unknown, EditCommandForm>
  >["mutate"]
>[1];

export type Mutator<
  F extends
    | TemplateTrainPathEditCommandForm
    | TemplateTimelineElementEditCommandForm,
> = (command: F, option?: MutationCustomizeOptions) => Promise<void>;

export function warningsIncludes<W extends { kind: string }>(
  warnings: DeepReadonly<W[]>,
  kind: W["kind"],
): boolean {
  return warnings.some((w) => w.kind === kind);
}
