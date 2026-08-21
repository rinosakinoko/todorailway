import {
  DraftTrainPathOrSpaceTimeView,
  DraftTrainPathWarning,
  TrainPathEditCommandForm,
} from "../../../../../bindings/contracts";

import { InlineTimeDeltaEditor } from "../../../components/inlineEditor";
import { OpenFoldState } from "../../../utils";

import TrainPathHeader from "./header";
import TrainPathArticle from "./article";

import { useCallback, useMemo } from "react";
import { useScheduleEditInfo } from "../../infoStore";

import { TrainPathProvider } from "./context";
import { Mutator } from "../..";
import { DeepReadonly } from "../../../../../utils/customUtilityTypes";
import { ChevronRight, Trash2 } from "lucide-react";
import GlassCard from "../../../../../components/GlassCard";
import WithTip from "../../../../../components/WithTip";
import { t } from "i18next";
import GuardedButton from "../../../../../components/GuardedButton";

export default function TrainPathOrTimeSpace({
  itemIndex,
  dragHandle,
  openFoldState,
}: {
  itemIndex: number;
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}) {
  const mutateSchedule = useScheduleEditInfo((_, m) => m);
  const view = useScheduleEditInfo((i) => i.view.trainPaths[itemIndex]);

  const scheduleWarnings = useScheduleEditInfo((i) => i.warnings);

  // useMemo/useCallbackで参照固定することで、useEffectの依存関係に入れても無限ループしないようにする
  const warnings = useMemo(() => {
    return scheduleWarnings
      .filter((w) => w.kind === "trainPath")
      .filter((w) => w.index === itemIndex)
      .flatMap((w) => w.details);
  }, [scheduleWarnings]);

  const mutate = useCallback(
    async (command: TrainPathEditCommandForm) => {
      await mutateSchedule({
        kind: "editTrainPath",
        index: itemIndex,
        command,
      });
    },
    [mutateSchedule, itemIndex],
  );

  const deleteTrainPath = useCallback(() => {
    mutateSchedule({ kind: "removeFromTrainPaths", index: itemIndex });
  }, [mutateSchedule, itemIndex]);

  if (!view) {
    return <></>;
  }
  console.log(`${view.kind}-${itemIndex} render`);
  return (
    <section>
      <GlassCard className="p-3" radius={15}>
        {view.kind === "trainPath" && (
          <TrainPathProvider
            view={view.view}
            warnings={warnings}
            mutateTrainPath={mutate}
            deleteTrainPath={deleteTrainPath}
          >
            <TrainPath dragHandle={dragHandle} openFoldState={openFoldState} />
          </TrainPathProvider>
        )}
        {view.kind === "spaceTime" && (
          <SpaceTime
            view={view}
            warnings={warnings}
            mutateTrainPath={mutate}
            deleteTrainPath={deleteTrainPath}
            dragHandle={dragHandle}
          ></SpaceTime>
        )}
      </GlassCard>
    </section>
  );
}

function TrainPath({
  dragHandle,
  openFoldState: { isOpen, toggleFoldState },
}: {
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}) {
  const toggleOpenBtn = useMemo(
    () => (
      <button onClick={toggleFoldState}>
        <ChevronRight
          className={`transition-transform duration-200 ${isOpen ? "rotate-90" : ""}`}
        />
      </button>
    ),
    [isOpen, toggleFoldState],
  );
  return (
    <>
      <TrainPathHeader dragHandle={dragHandle} toggleOpenBtn={toggleOpenBtn} />
      <div
        style={{
          transition: "max-height 0.2s ease-out, opacity 0.2s  ease-out",
          ...(isOpen ? {} : { maxHeight: 0, opacity: 0 }),
        }}
      >
        <TrainPathArticle />
      </div>
    </>
  );
}

function SpaceTime({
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
