import { t } from "i18next";

import { InlineTextEditor, InlineTrainTypeEditor } from "../../../components";

import { TriangleAlert } from "lucide-react";
import { useTrainPath } from "./useTrainPath";
import { useMemo } from "react";
import { useScheduleEditInfo } from "../../infoStore";

export default function TrainPathHeader({
  dragHandle,
  toggleOpenBtn,
  pathId,
}: {
  dragHandle: React.ReactNode;
  toggleOpenBtn: React.ReactNode;
  pathId: string;
}) {
  const { view, mutateTrainPath, warningsFilter } = useTrainPath(pathId);

  const scheduleWarnings = useScheduleEditInfo((i) => i.warnings);
  const warnings = useMemo(() => {
    return scheduleWarnings.filter(warningsFilter).flatMap((w) => w.details);
  }, [scheduleWarnings, warningsFilter]);

  const w = {
    hasInvalidTotalDurationWarning: warnings.some(
      (w) => w.kind === "invalidTotalDuration",
    ),
    hasEmptyTrainPathWarning: warnings.some((w) => w.kind === "emptyTrainPath"),
    hasTimelineElementWarning: warnings.some(
      (w) => w.kind === "timelineElement",
    ),
    warningsCount: warnings.length,
  };
  if (!view) {
    return <></>;
  }
  return (
    <>
      <header className="flex max-w-full flex-row items-center justify-between gap-2">
        <div className="w-[10%]">{dragHandle}</div>
        <h2 className="flex w-[80%] flex-row items-center justify-start gap-2">
          <InlineTrainTypeEditor
            exclude={["extra"]}
            defaultTrainType={view.view.trainType ?? undefined}
            onConfirm={(t) => {
              mutateTrainPath({ kind: "setTrainType", train_type: t });
            }}
          />

          <InlineTextEditor
            defaultValue={view.view.name ?? undefined}
            onConfirm={(text) => {
              mutateTrainPath({ kind: "setName", name: text });
            }}
            className="overflow-hidden text-ellipsis"
            placeholder={t("edit.schedule.trainPath.namePlaceholder")}
          />
          {w.warningsCount > 0 && (
            <span className="text-sm text-red-500">
              <TriangleAlert size={20} />
            </span>
          )}
        </h2>
        <div className="w-[10%]">{toggleOpenBtn}</div>
      </header>
    </>
  );
}
