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
        </h2>
        <div className="w-[10%]">{toggleOpenBtn}</div>
      </header>
      <WarningMessage
        message={t("edit.schedule.trainPath.warning.notNamed")}
        isVisible={w.hasNotNamedWarning}
      />
      <WarningMessage
        message={t("edit.schedule.trainPath.warning.withoutTrainType")}
        isVisible={w.hasWithoutTrainTypeWarning}
      />
      <WarningMessage
        message={t("edit.schedule.trainPath.warning.invalidTotalDuration")}
        isVisible={w.hasInvalidTotalDurationWarning}
      />
      <WarningMessage
        message={t("edit.schedule.trainPath.warning.emptyTrainPath")}
        isVisible={w.hasEmptyTrainPathWarning}
      />
      <WarningMessage
        message={t("edit.schedule.trainPath.warning.timelineElement")}
        isVisible={w.hasTimelineElementWarning}
      />
    </>
  );
}
