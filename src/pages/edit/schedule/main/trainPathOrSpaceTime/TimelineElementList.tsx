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
import { TextInputWithAction } from "../../../components/inlineEditor";
import { t } from "i18next";
import { TrainType } from "../../../../../bindings/type";
import { deriveSegmentAndBufferDurationSecFromTrainType } from "../../../../../utils/trainTypes";

export default function ElementsList({
  trainType,
  pathId,
  views,
  mutateTrainPath,
}: DeepReadonly<{
  trainType: TrainType;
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

  const durations = deriveSegmentAndBufferDurationSecFromTrainType(trainType);

  const {
    sortController,
    draggingItemSortId,
    isAnyoneDragging,
    sortableLocalItems: itemsWithSortId,
  } = useLocalizedSort(views);
  const elemsAreEmpty = views.length === 0;
  return (
    <article className="pt-3">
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
          <section className="flex flex-col gap-2.5">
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
          </section>
          {/* --- 追加ボタンエリア --- */}
          {/* gap-2.5 のフローにそのまま乗せて配置。少し高さを確保する */}
          <nav
            className={`relative h-12 transition-opacity duration-150 ${isAnyoneDragging ? "opacity-0" : ""}`}
          >
            {/* --- 路線図風のライン --- */}
            <div
              className={`absolute bottom-2 left-10 z-10 w-5 rounded-b-full bg-sky-500 ${elemsAreEmpty ? "hidden" : "-top-2 rounded-t-full"}`}
            />
            {/* --- 追加ボタン --- */}
            <div className="absolute top-2 bottom-5.5 left-8.5 z-20 flex h-8 w-8 flex-row items-center justify-center rounded-full border-4 border-sky-500 bg-white">
              <Plus size={20} className="font-bold text-sky-500" />
            </div>
            {/* --- 入力フィールド --- */}
            <div className="relative z-0 flex w-full flex-col gap-3 rounded-lg bg-gray-600 p-2 pl-20">
              <TextInputWithAction
                onConfirm={(name) => {
                  mutateTrainPath({
                    kind: "pushTimelineElement",
                    name,
                    segment_duration_sec: durations.segment,
                    buffer_duration_sec: durations.buffer,
                  });
                }}
                className={`flex w-full items-center justify-center transition-transform`}
                placeholder={t(
                  "edit.schedule.trainPath.timelineElement.typeNewTimelineElementTitleHere",
                )}
              />
            </div>
          </nav>
        </div>
      </SortableList>
    </article>
  );
}
