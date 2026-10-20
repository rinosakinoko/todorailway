import { useCallback } from "react";
import { useScheduleEditInfo } from "../../infoStore";
import { DeepReadonly } from "../../../../../utils/customUtilityTypes";
import {
  DraftScheduleWarning,
  TrainPathEditCommandForm,
} from "../../../../../bindings/contracts";
import { Mutator } from "../..";
import { DrawerControls } from "../../../../../components/PageWithDrawer";
import { SortableItem, SortableList } from "../../../components";

export function TrainPath({
  pathId,
  dragHandle,
  drawerControls,
}: {
  pathId: string;
  dragHandle: React.ReactNode;
  drawerControls: DrawerControls;
}) {
  const { view, warningsFilter, mutateTrainPath, deleteTrainPath } =
    useTrainPath(pathId);

  if (!view) {
    return <p>Train path not found</p>;
  }

  type SortFn = Parameters<typeof SortableList>[0]["sortFn"];
  const sortFn: SortFn = async ({ from, to }, options) => {
    await mutateTrainPath(
      {
        kind: "reorderTimelineElement",
        from_index: from,
        to_index: to,
      },
      options,
    );
  };
  const path = view.view;
  return (
    <article>
      <header className="flex flex-row items-center gap-2">
        <div>{dragHandle}</div>
        <div>
          <h3>{path.name}</h3>
        </div>
      </header>
      <div>
        <SortableList sortFn={sortFn}>
          {path.timelineElements.map((element, index) => (
            <SortableItem id={element.id} key={element.id} index={index}>
              {(handle) => (
                <div className="flex flex-row items-center gap-2 rounded-md bg-mist-800 p-2">
                  <div>{handle}</div>
                  <div>{element.name}</div>
                </div>
              )}
            </SortableItem>
          ))}
        </SortableList>
      </div>
    </article>
  );
}

function useTrainPath(pathId: string) {
  const view = useScheduleEditInfo((s) =>
    s.view.trainPaths.find(
      (p): p is Extract<typeof p, { kind: "trainPath" }> =>
        p.kind === "trainPath" && p.view.trainPathId === pathId,
    ),
  );

  const warningsFilter = useCallback(
    (
      w: DeepReadonly<DraftScheduleWarning>,
    ): w is Extract<typeof w, { kind: "trainPath" }> =>
      w.kind === "trainPath" && w.id === pathId,
    [pathId],
  );

  const mutateSchedule = useScheduleEditInfo((_, m) => m);
  const mutateTrainPath: Mutator<TrainPathEditCommandForm> = useCallback(
    async (command: TrainPathEditCommandForm) => {
      await mutateSchedule({ kind: "editTrainPath", id: pathId, command });
    },
    [mutateSchedule, pathId],
  );
  const deleteTrainPath = useCallback(async () => {
    await mutateSchedule({ kind: "removeTrainPath", id: pathId });
  }, [mutateSchedule, pathId]);

  return {
    view,
    warningsFilter,
    mutateTrainPath,
    deleteTrainPath,
  };
}
