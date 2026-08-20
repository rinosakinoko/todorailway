import { t } from "i18next";

import { InlineTextEditor } from "../../../components";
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
    <header className="flex flex-row">
      {dragHandle}
      <h2 className="flex flex-row">
        <InlineTextEditor
          defaultValue={view.name || undefined}
          onConfirm={(text) => {
            mutateTrainPath({ kind: "setName", name: text });
          }}
          placeholder={t("edit.schedule.trainPath.namePlaceholder")}
        />
        {toggleOpenBtn}
      </h2>
    </header>
  );
}
