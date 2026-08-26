import {
  DraftScheduleWarning,
  DraftTrainPathOrSpaceTimeView,
  TrainPathEditCommandForm,
} from "../../../../../bindings/contracts";

import { InlineTimeDeltaEditor } from "../../../components/inlineEditor";
import { Mutator } from "../..";
import { DeepReadonly } from "../../../../../utils/customUtilityTypes";
import { Trash2 } from "lucide-react";

import { t } from "i18next";
import GuardedButton from "../../../../../components/GuardedButton";
import { WarningMessage } from "../../../components";
import { useScheduleEditInfo } from "../../infoStore";

export default function SpaceTime({
  view,
  mutateTrainPath,
  deleteTrainPath,
  dragHandle,
  itemIndex,
}: DeepReadonly<{
  view: Extract<DraftTrainPathOrSpaceTimeView, { kind: "spaceTime" }>;
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  deleteTrainPath: () => void;
  itemIndex: number;
}> & { dragHandle: React.ReactNode }) {
  const scheduleWarnings = useScheduleEditInfo((i) => i.warnings);
  const warnings = scheduleWarnings
    .filter((w) => w.kind === "spaceTimeNotPositive")
    .filter((w) => w.index === itemIndex);
  return (
    <div className="flex flex-col gap-2">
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
          className="flex h-8 w-8 flex-row items-center justify-center gap-1 rounded-md p-1 transition-transform hover:scale-105 active:scale-95"
          onClick={deleteTrainPath}
          confirmMessage={t("edit.schedule.spaceTime.deleteConfirm")}
          confirmButtonLabel={t("edit.schedule.spaceTime.deleteConfirmButton")}
          cancelButtonLabel={t("edit.schedule.spaceTime.deleteCancelButton")}
        >
          <Trash2 size={20} />
        </GuardedButton>
      </div>
      <WarningMessage
        messages={[t("edit.schedule.trainPath.warning.invalidTotalDuration")]}
        isVisible={warnings.some((w) => w.kind === "spaceTimeNotPositive")}
      />
    </div>
  );
}
