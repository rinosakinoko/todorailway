import { DrawerControls } from "../../../../../components/PageWithDrawer";
import { SortableItem, SortableList } from "../../../components";
import { useScheduleEditInfo } from "../../infoStore";
import { useShallow } from "zustand/shallow";
import { TrainPath } from "./TrainPath";
import { TextInputWithAction } from "../../../components/inlineEditor";

export function TrainPathOrSpaceTimeList({
  drawerControls,
}: {
  drawerControls: DrawerControls;
}) {
  const trainPathList = useScheduleEditInfo(
    useShallow((i) => i.view.trainPaths),
  );

  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  type SortFn = Parameters<typeof SortableList>[0]["sortFn"];
  const sortFn: SortFn = async ({ from, to }, options) => {
    await mutateSchedule(
      {
        kind: "reorderTrainPath",
        from_index: from,
        to_index: to,
      },
      options,
    );
  };

  return (
    <div className="flex w-full max-w-150 flex-col">
      <SortableList sortFn={sortFn}>
        {trainPathList.map((item, index) => (
          <SortableItem
            key={
              item.kind === "trainPath" ? item.view.trainPathId : item.id_key
            }
            id={item.kind === "trainPath" ? item.view.trainPathId : item.id_key}
            index={index}
          >
            {(handle) => (
              <div className="py-2">
                {item.kind === "trainPath" ? (
                  <TrainPath
                    pathId={item.view.trainPathId}
                    dragHandle={handle}
                    drawerControls={drawerControls}
                  />
                ) : (
                  <p className="mt-4 flex flex-row items-center gap-2 rounded-md bg-mist-800">
                    {handle} {item.duration_sec}
                  </p>
                )}
              </div>
            )}
          </SortableItem>
        ))}
      </SortableList>
      <div>
        <TextInputWithAction
          placeholder="トレパス名を入力して新規追加"
          onConfirm={(name) =>
            mutateSchedule({ kind: "pushTrainPath", name, train_type: "local" })
          }
        />
      </div>
    </div>
  );
}
