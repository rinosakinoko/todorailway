import { Plus } from "lucide-react";
import TimelineElement from "./TimelineElement";
import { Mutator } from "../..";
import {
  DraftTimelineElementView,
  DraftTrainPathWarning,
  TrainPathEditCommandForm,
} from "../../../../../bindings/contracts";
import { DeepReadonly } from "../../../../../utils/customUtilityTypes";
import { SortableList } from "../../../components";
import {
  DummyDragHandle,
  SortableItem,
  useLocalizedSort,
} from "../../../components/sortable";

export default function ElementsList({
  pathId,
  views,
  mutateTrainPath,
}: DeepReadonly<{
  pathId: string;
  views: DraftTimelineElementView[];
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
}>) {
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

  const {
    sortController,
    draggingItemSortId,
    isAnyoneDragging,
    sortableLocalItems: itemsWithSortId,
  } = useLocalizedSort(views);
  return (
    <div className="pt-3">
      <SortableList
        itemsWithSortId={itemsWithSortId}
        sortFn={sortFn}
        sortController={sortController}
        draggingOverlayChildren={
          <TimelineElement
            elemId={
              itemsWithSortId.find((i) => i.sortId === draggingItemSortId)?.item
                .id ?? "nobody being dragged"
            }
            pathId={pathId}
            dragHandle={<DummyDragHandle />}
          />
        }
      >
        <div className="flex flex-col gap-2.5 pb-3">
          {itemsWithSortId.map(({ item, sortId, originalIndex }) => {
            return (
              <SortableItem id={sortId} key={item.id}>
                {(dragHandle) => {
                  return (
                    <TimelineElement
                      elemId={item.id}
                      pathId={pathId}
                      dragHandle={dragHandle}
                      isFirst={originalIndex === 0}
                    />
                  );
                }}
              </SortableItem>
            );
          })}
          {/* --- 追加ボタンエリア --- */}
          {/* gap-2.5 のフローにそのまま乗せて配置。少し高さを確保する */}
          <div className={`relative h-12`}>
            <button
              className={`absolute top-3 left-7.5 z-20 flex h-10 w-10 items-center justify-center rounded-full border-4 border-cyan-400 bg-white text-center text-2xl font-bold text-cyan-400 transition-transform hover:scale-110 active:scale-95 ${isAnyoneDragging ? "hidden" : ""}`}
              onClick={() => {
                mutateTrainPath({
                  kind: "pushTimelineElement",
                  name: "new timeline element",
                  segment_duration_sec: 25,
                  buffer_duration_sec: 5,
                });
              }}
            >
              <Plus strokeWidth={3} size={20} />
            </button>
          </div>
        </div>
      </SortableList>
    </div>
  );
}
