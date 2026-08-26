import { t } from "i18next";

import {
  InlineTextEditor,
  InlineTrainTypeEditor,
  WarningMessage,
} from "../../../components";
import { useTrainPath } from "./TrainPathOrSpaceTimeContext";

export default function TrainPathHeader({
  dragHandle,
  toggleOpenBtn,
}: {
  dragHandle: React.ReactNode;
  toggleOpenBtn: React.ReactNode;
}) {
  const { view, mutateTrainPath, warnings } = useTrainPath();
  return (
    <>
      <header className="flex max-w-full flex-row items-center justify-between gap-2">
        <div className="w-[10%]">{dragHandle}</div>
        <h2 className="flex w-[80%] flex-row items-center justify-start gap-2">
          <InlineTrainTypeEditor
            exclude={["extra"]}
            defaultTrainType={view.trainType ? view.trainType : undefined}
            onConfirm={(t) => {
              mutateTrainPath({ kind: "setTrainType", train_type: t });
            }}
          />

          <InlineTextEditor
            defaultValue={view.name || undefined}
            onConfirm={(text) => {
              mutateTrainPath({ kind: "setName", name: text });
            }}
            className="overflow-hidden text-ellipsis"
            placeholder={t("edit.schedule.trainPath.namePlaceholder")}
          />
        </h2>
        <div className="w-[10%]">{toggleOpenBtn}</div>
      </header>
      <WarningMessage
        messages={[t("edit.schedule.trainPath.warning.notNamed")]}
        isVisible={warnings.some((w) => w.kind === "notNamed")}
      />
      <WarningMessage
        messages={[t("edit.schedule.trainPath.warning.withoutTrainType")]}
        isVisible={warnings.some((w) => w.kind === "withoutTrainType")}
      />
    </>
  );
}
