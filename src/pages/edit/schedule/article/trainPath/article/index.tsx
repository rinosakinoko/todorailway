import { t } from "i18next";
import { Mutator } from "../../..";
import { SortableItem, SortableList } from "../../../../components";
import {
  DraftTimelineElementView,
  DraftTrainPathWarning,
  TrainPathEditCommandForm,
} from "../../../../../../bindings/contracts";
import TimelineElement from "./timelineElement";

import { useTrainPath } from "../context";
import { DeepReadonly } from "../../../../../../utils/customUtilityTypes";
import {
  DummyDragHandle,
  useLocalizedSort,
} from "../../../../components/sortable";
import { Plus, Trash2 } from "lucide-react";
import WithTip from "../../../../../../components/WithTip";
import GuardedButton from "../../../../../../components/GuardedButton";

export default function TrainPathArticle() {
  const { view, warnings, mutateTrainPath, deleteTrainPath } = useTrainPath();
  return (
    <article className="gap2 flex flex-col">
      <ElementsList
        views={view.timelineElements}
        mutateTrainPath={mutateTrainPath}
        warnings={warnings}
      />
      <div className="flex flex-row justify-end gap-2">
        <WithTip description={t("edit.schedule.trainPath.delete")}>
          <GuardedButton
            className="flex h-8 w-8 flex-row items-center justify-center gap-1 rounded-md p-1 text-red-600 transition-transform hover:scale-105 active:scale-95"
            onClick={deleteTrainPath}
            confirmMessage={t("edit.schedule.trainPath.deleteConfirm", {
              pathName:
                view.name || t("edit.schedule.trainPath.namePlaceholder"),
            })}
            confirmButtonLabel={t(
              "edit.schedule.trainPath.deleteConfirmButton",
            )}
            cancelButtonLabel={t("edit.schedule.trainPath.deleteCancelButton")}
          >
            <Trash2 size={20} />
          </GuardedButton>
        </WithTip>
      </div>
    </article>
  );
}

function ElementsList({
  views,
  mutateTrainPath,
}: DeepReadonly<{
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
    <div className="pt-5">
      <SortableList
        itemsWithSortId={itemsWithSortId}
        sortFn={sortFn}
        sortController={sortController}
        draggingOverlayChildren={
          <TimelineElement
            index={itemsWithSortId.findIndex(
              (i) => i.sortId === draggingItemSortId,
            )}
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
                      index={originalIndex}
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
                mutateTrainPath({ kind: "pushTimelineElement" });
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
