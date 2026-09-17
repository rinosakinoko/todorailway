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
import { DeepReadonly } from "../../../utils/customUtilityTypes";
import { toastSuccess } from "../../../utils/toast";

import {
  initTemplateTrainPathEditInfoStore,
  resetTemplateTrainPathEditInfoStore,
  updateTemplateTrainPathEditInfoStore,
} from "./infoStore";
import { TemplateTrainPathHeader } from "./header";
import { TemplateTrainPathMain } from "./main";
import { EditNavBar } from "../components/EditNavBar";
import { t } from "i18next";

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
      <article className="flex flex-col items-center justify-center gap-3 p-1 pb-20">
        <h1 className="sr-only">{t("edit.templateTrainPath.pageTitle")}</h1>
        <EditNavBar
          close={() => mutation.mutate({ kind: "close" })}
          finalize={async () => {
            try {
              await mutation.mutateAsync({ kind: "finalize" });
              toastSuccess("");
            } catch (error) {
              toastSuccess("Error : " + String(error));
            }
          }}
          finalizeDisabled={finalizeDisabled}
          notReEditable
        />
        <div className="flex w-full max-w-2xl flex-col gap-2 rounded-xl border-2 border-gray-600 p-3">
          <TemplateTrainPathHeader />
          <TemplateTrainPathMain />
        </div>
      </article>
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
