import { SortableItem, SortableList } from "../../../components";
import { useScheduleEditInfo } from "../../infoStore";
import { useShallow } from "zustand/shallow";

export function TrainPathOrSpaceTimeList() {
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
    <ul className="flex flex-col">
      <SortableList sortFn={sortFn}>
        {trainPathList.map((item, index) => (
          <SortableItem
            key={
              item.kind === "trainPath" ? item.view.trainPathId : item.id_key
            }
            id={item.kind === "trainPath" ? item.view.trainPathId : item.id_key}
            index={index}
            style="flex flex-row gap-2 items-center rounded-md bg-mist-800 mt-4"
          >
            {item.kind === "trainPath" ? (
              <p>{item.view.name}</p>
            ) : (
              <p>{item.duration_sec}</p>
            )}
          </SortableItem>
        ))}
      </SortableList>
    </ul>
  );
}
