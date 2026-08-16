import { t } from "i18next";
import { Mutator } from "../..";
import {
  DraftTrainPathView,
  TrainPathEditCommandForm,
} from "../../../../../bindings/contracts";
import { InlineTextEditor } from "../../../components";

export default function TrainPathHeader({
  view,
  mutateTrainPath,
  dragHandle,
  toggleOpenBtn,
}: {
  view: DraftTrainPathView;
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  dragHandle: React.ReactNode;
  toggleOpenBtn: React.ReactNode;
}) {
  return (
    <header>
      {dragHandle}
      <h2>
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
