import { t } from "i18next";

import { InlineTextEditor, InlineTrainTypeEditor } from "../../../components";
import { useTrainPath } from "./TrainPathOrSpaceTimeContext";
import { TriangleAlert } from "lucide-react";

export default function TrainPathHeader({
  dragHandle,
  toggleOpenBtn,
}: {
  dragHandle: React.ReactNode;
  toggleOpenBtn: React.ReactNode;
}) {
  const { view, mutateTrainPath, warnings } = useTrainPath();

  const w = {
    hasNotNamedWarning: warnings.some((w) => w.kind === "notNamed"),
    hasWithoutTrainTypeWarning: warnings.some(
      (w) => w.kind === "withoutTrainType",
    ),
    hasInvalidTotalDurationWarning: warnings.some(
      (w) => w.kind === "invalidTotalDuration",
    ),
    hasEmptyTrainPathWarning: warnings.some((w) => w.kind === "emptyTrainPath"),
    hasTimelineElementWarning: warnings.some(
      (w) => w.kind === "timelineElement",
    ),
    warningsCount: warnings.length,
  };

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
            isError={w.hasWithoutTrainTypeWarning}
          />

          <InlineTextEditor
            defaultValue={view.name || undefined}
            onConfirm={(text) => {
              mutateTrainPath({ kind: "setName", name: text });
            }}
            className="overflow-hidden text-ellipsis"
            placeholder={t("edit.schedule.trainPath.namePlaceholder")}
            isError={w.hasNotNamedWarning}
          />
          {w.warningsCount > 0 && (
            <span className="text-sm text-red-700">
              <TriangleAlert size={20} />
            </span>
          )}
        </h2>
        <div className="w-[10%]">{toggleOpenBtn}</div>
      </header>
    </>
  );
}
