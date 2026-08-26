import { TrainPathEditCommandForm } from "../../../../../bindings/contracts";
import { OpenFoldState } from "../../../utils";
import { useCallback, useMemo } from "react";
import { useScheduleEditInfo } from "../../infoStore";
import { TrainPathProvider } from "./TrainPathOrSpaceTimeContext";
import GlassCard from "../../../../../components/GlassCard";
import TrainPath from "./TrainPath";
import SpaceTime from "./SpaceTime";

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
  const trainPathWarnings = useMemo(() => {
    return scheduleWarnings
      .filter((w) => w.kind === "trainPath")
      .filter((w) => w.index === itemIndex)
      .flatMap((w) => w.details);
  }, [scheduleWarnings, itemIndex]);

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
            warnings={trainPathWarnings}
            mutateTrainPath={mutate}
            deleteTrainPath={deleteTrainPath}
          >
            <TrainPath dragHandle={dragHandle} openFoldState={openFoldState} />
          </TrainPathProvider>
        )}
        {view.kind === "spaceTime" && (
          <SpaceTime
            view={view}
            mutateTrainPath={mutate}
            deleteTrainPath={deleteTrainPath}
            dragHandle={dragHandle}
            itemIndex={itemIndex}
          ></SpaceTime>
        )}
      </GlassCard>
    </section>
  );
}
