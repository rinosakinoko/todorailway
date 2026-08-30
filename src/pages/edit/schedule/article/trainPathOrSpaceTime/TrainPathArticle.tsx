import { Trash2 } from "lucide-react";
import GuardedButton from "../../../../../components/GuardedButton";

import { useTrainPath } from "./TrainPathOrSpaceTimeContext";
import { t } from "i18next";
import ElementsList from "./TimelineElementList";
import { WarningMessage } from "../../../components";

export default function TrainPathArticle() {
  const { view, warnings, mutateTrainPath, deleteTrainPath } = useTrainPath();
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
    <article className="gap2 flex flex-col">
      <ElementsList
        views={view.timelineElements}
        mutateTrainPath={mutateTrainPath}
        warnings={warnings}
      />
      <div className="flex flex-row justify-end gap-2">
        <GuardedButton
          className="flex h-8 w-8 flex-row items-center justify-center gap-1 rounded-md p-1 transition-transform hover:scale-105 active:scale-95"
          onClick={deleteTrainPath}
          confirmMessage={t("edit.schedule.trainPath.deleteConfirm", {
            pathName: view.name || t("edit.schedule.trainPath.namePlaceholder"),
          })}
          confirmButtonLabel={t("edit.schedule.trainPath.deleteConfirmButton")}
          cancelButtonLabel={t("edit.schedule.trainPath.deleteCancelButton")}
        >
          <Trash2 size={20} />
        </GuardedButton>
      </div>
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
    </article>
  );
}
