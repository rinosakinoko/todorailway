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

import {
  initTemplateTrainPathEditInfoStore,
  resetTemplateTrainPathEditInfoStore,
  updateTemplateTrainPathEditInfoStore,
} from "./infoStore";

import { t } from "i18next";
import { PageWithDrawer } from "../../../components/PageWithDrawer";
import { TemplateTrainPathHeaderContent } from "./TemplateTrainPathHeaderContent";
import { TemplateTrainPathMainSection } from "./TemplateTrainPathMainSection";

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
      [mutation],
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

  return (
    <>
      <article className="flex flex-row">
        <header className="relative w-100 min-w-70">
          <div className="sticky top-0 left-0 h-screen w-full">
            <h2 className="sr-only">{t("edit.templateTrainPath.pageTitle")}</h2>
            <TemplateTrainPathHeaderContent mutation={mutation} />
          </div>
        </header>
        <div className="h-full w-full">
          <PageWithDrawer>
            {(ctrls) => <TemplateTrainPathMainSection drawerControls={ctrls} />}
          </PageWithDrawer>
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
> = (_command: F, _option?: MutationCustomizeOptions) => Promise<void>;

export function warningsIncludes<W extends { kind: string }>(
  warnings: DeepReadonly<W[]>,
  kind: W["kind"],
): boolean {
  return warnings.some((w) => w.kind === kind);
}
