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

export default function TrainPathOrTimeSpace({
  itemIndex,
  dragHandle,
  openFoldState,
}: {
  itemIndex: number;
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}) {
  const [mutateSchedule, view, scheduleWarnings] = useScheduleEditInfo(
    (i, m) => [m, i.view.trainPaths[itemIndex], i.warnings],
  );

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

  console.log("TrainPathOrTimeSpace", { view, warnings, itemIndex });
  return (
    <section className="glass p-5">
      {view.kind === "trainPath" && (
        <TrainPath
          view={view.view}
          warnings={warnings}
          mutateTrainPath={mutate}
          deleteTrainPath={deleteTrainPath}
          dragHandle={dragHandle}
          openFoldState={openFoldState}
        ></TrainPath>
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
    </section>
  );
}

type TrainPathProviderProps = Parameters<typeof TrainPathProvider>[0];
function TrainPath({
  view,
  warnings,
  mutateTrainPath,
  deleteTrainPath,
  dragHandle,
  openFoldState: { isOpen, toggleFoldState },
}: TrainPathProviderProps & {
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}) {
  return (
    <TrainPathProvider
      view={view}
      warnings={warnings}
      mutateTrainPath={mutateTrainPath}
      deleteTrainPath={deleteTrainPath}
    >
      <TrainPathHeader
        dragHandle={dragHandle}
        toggleOpenBtn={<button onClick={toggleFoldState}>Toggle</button>}
      />

      {isOpen && <TrainPathArticle />}
    </TrainPathProvider>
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
    <>
      {dragHandle}
      <InlineTimeDeltaEditor
        onConfirm={(sec) => {
          mutateTrainPath({ kind: "setSpaceTime", duration_sec: sec });
        }}
        defaultValueSec={view.duration_sec}
      />
    </>
  );
}
