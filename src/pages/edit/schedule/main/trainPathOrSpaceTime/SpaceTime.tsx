import { InlineTimeDeltaMinutesEditor } from "../../../components/inlineEditor";

import { DeepReadonly } from "../../../../../utils/customUtilityTypes";
import { Trash2 } from "lucide-react";

import { t } from "i18next";
import GuardedButton from "../../../../../components/GuardedButton";
import { WarningMessage } from "../../../components";
import { useSpaceTime } from "./useTrainPath";
import { useScheduleEditInfo } from "../../infoStore";
import { useMemo } from "react";

export default function SpaceTime({
  dragHandle,
  idKey,
}: DeepReadonly<{
  idKey: string;
}> & { dragHandle: React.ReactNode }) {
  const { view, deleteSpaceTime, setSpaceTimeDuration, warningsFilter } =
    useSpaceTime(idKey);

  const scheduleWarnings = useScheduleEditInfo((i) => i.warnings);
  const warnings = useMemo(() => {
    return scheduleWarnings.filter(warningsFilter);
  }, [scheduleWarnings, warningsFilter]);

  if (!view) return <></>;
  return (
    <div className="flex flex-col gap-2">
      <div className="flex flex-row items-center justify-between gap-2">
        {dragHandle}
        <div>
          <InlineTimeDeltaMinutesEditor
            onConfirm={(sec) => {
              setSpaceTimeDuration(sec);
            }}
            defaultValueSec={view.duration_sec}
          />
        </div>
        <GuardedButton
          className="flex h-8 w-8 flex-row items-center justify-center gap-1 rounded-md p-1 transition-transform hover:scale-105 active:scale-95"
          onClick={deleteSpaceTime}
          confirmMessage={t("edit.schedule.spaceTime.deleteConfirm")}
          confirmButtonLabel={t("edit.schedule.spaceTime.deleteConfirmButton")}
          cancelButtonLabel={t("edit.schedule.spaceTime.deleteCancelButton")}
          confirmButtonColor="red"
        >
          <Trash2 size={20} />
        </GuardedButton>
      </div>
      <WarningMessage
        message={t("edit.schedule.trainPath.warning.invalidTotalDuration")}
        isVisible={warnings.some((w) => w.kind === "invalidSpaceTime")}
      />
    </div>
  );
}
