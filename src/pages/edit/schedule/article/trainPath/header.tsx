import { t } from "i18next";

import { InlineTextEditor, InlineTrainTypeEditor } from "../../../components";
import { useTrainPath } from "./context";

export default function TrainPathHeader({
  dragHandle,
  toggleOpenBtn,
}: {
  dragHandle: React.ReactNode;
  toggleOpenBtn: React.ReactNode;
}) {
  const { view, mutateTrainPath } = useTrainPath();
  return (
    <header className="flex max-w-full flex-row items-center justify-between gap-2">
      {dragHandle}
      <h2 className="flex w-full flex-row items-center justify-start gap-2">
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
          className="w-40 overflow-hidden text-ellipsis"
          placeholder={t("edit.schedule.trainPath.namePlaceholder")}
        />
      </h2>
      {toggleOpenBtn}
    </header>
  );
}
