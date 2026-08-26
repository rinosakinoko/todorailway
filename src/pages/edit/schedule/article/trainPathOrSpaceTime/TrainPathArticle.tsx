import { Trash2 } from "lucide-react";
import GuardedButton from "../../../../../components/GuardedButton";

import { useTrainPath } from "./TrainPathOrSpaceTimeContext";
import { t } from "i18next";
import ElementsList from "./TimelineElementList";

export default function TrainPathArticle() {
  const { view, warnings, mutateTrainPath, deleteTrainPath } = useTrainPath();
  return (
    <article className="gap2 flex flex-col">
      <ElementsList
        views={view.timelineElements}
        mutateTrainPath={mutateTrainPath}
        warnings={warnings}
      />
      <div className="flex flex-row justify-end gap-2">
        <GuardedButton
          className="flex h-8 w-8 flex-row items-center justify-center gap-1 rounded-md p-1 text-red-600 transition-transform hover:scale-105 active:scale-95"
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
    </article>
  );
}
