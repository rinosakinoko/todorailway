import {
  DraftTrainPathOrSpaceTimeView,
  DraftTrainPathWarning,
  TrainPathEditCommandForm,
} from "../../../../../../bindings/contracts";

import { InlineTimeDeltaEditor } from "../../../../components/inlineEditor";
import { Mutator } from "../../..";
import { DeepReadonly } from "../../../../../../utils/customUtilityTypes";
import { Trash2 } from "lucide-react";

import { t } from "i18next";
import GuardedButton from "../../../../../../components/GuardedButton";

export default function SpaceTime({
  view,
  warnings,
  mutateTrainPath,
  deleteTrainPath,
  dragHandle,
}: DeepReadonly<{
  view: Extract<DraftTrainPathOrSpaceTimeView, { kind: "spaceTime" }>;
  warnings: DraftTrainPathWarning[];
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  deleteTrainPath: () => void;
}> & { dragHandle: React.ReactNode }) {
  return (
    <div className="flex flex-row items-center justify-between gap-2">
      {dragHandle}
      <div>
        <InlineTimeDeltaEditor
          onConfirm={(sec) => {
            mutateTrainPath({ kind: "setSpaceTime", duration_sec: sec });
          }}
          defaultValueSec={view.duration_sec}
        />
      </div>
      <GuardedButton
        className="flex h-8 w-8 flex-row items-center justify-center gap-1 rounded-md p-1 text-red-600 transition-transform hover:scale-105 active:scale-95"
        onClick={deleteTrainPath}
        confirmMessage={t("edit.schedule.spaceTime.deleteConfirm")}
        confirmButtonLabel={t("edit.schedule.spaceTime.deleteConfirmButton")}
        cancelButtonLabel={t("edit.schedule.spaceTime.deleteCancelButton")}
      >
        <Trash2 size={20} />
      </GuardedButton>
    </div>
  );
}
