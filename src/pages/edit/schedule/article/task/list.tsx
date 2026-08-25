import { useShallow } from "zustand/shallow";
import { useScheduleEditInfo } from "../../infoStore";
import React, { useCallback, useMemo } from "react";
import { SortableList } from "../../../components";
import {
  DummyDragHandle,
  SortableItem,
  useLocalizedSort,
} from "../../../components/sortable";
import GlassCard from "../../../../../components/GlassCard";
import Task from "./item";
import { Plus } from "lucide-react";
import { TextInputWithAction } from "../../../components/inlineEditor";
import { t } from "i18next";

export default function TasksList({
  belongsToElementId,
  belongsOnly,
}: {
  belongsToElementId?: string;
  belongsOnly?: boolean;
}) {
  const taskIds = useScheduleEditInfo(
    useShallow((i) => i.view.tasks.map((v) => v.id)),
  );
  const belongingTaskOriginalIndices = useScheduleEditInfo(
    useShallow(
      (i) =>
        i.view.tasks
          .map((v, index) => {
            return v.elementId === belongsToElementId ? index : undefined;
          })
          .filter((t): t is number => typeof t === "number"),
      // 学習メモ：ここで`!!t`とすると、0までfalse扱いされてしまうので、`typeof t === "number"`で判定する必要がある
    ),
  );
  const taskList = useMemo(
    () =>
      taskIds.map((id) => ({
        id,
      })),
    [taskIds],
  );
  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  type SortFn = Parameters<typeof SortableList>[0]["sortFn"];
  const sortFn: SortFn = async ({ from, to }, options) => {
    await mutateSchedule(
      {
        kind: "reorderTask",
        from_index: from,
        to_index: to,
      },
      options,
    );
  };
  const {
    sortController,
    draggingItemSortId,

    sortableLocalItems: itemsWithSortId,
  } = useLocalizedSort(taskList);

  const isVisible = useCallback(
    (originalIndex: number) => {
      if (!belongsOnly) return true;
      return belongingTaskOriginalIndices.includes(originalIndex);
    },
    [belongsOnly, belongingTaskOriginalIndices],
  );
  return (
    <>
      <SortableList
        itemsWithSortId={itemsWithSortId}
        sortFn={sortFn}
        sortController={sortController}
        draggingOverlayChildren={
          <Task
            itemIndex={itemsWithSortId.findIndex(
              (i) => i.sortId === draggingItemSortId,
            )}
            dragHandle={<DummyDragHandle />}
            belongsToElementId={belongsToElementId}
          />
        }
      >
        <GlassCard className="flex flex-col gap-2.5 p-5" radius={20}>
          <div className="flex flex-row items-center justify-start gap-2.5 rounded-xl bg-white/50 p-3">
            <Plus size={20} />
            <TextInputWithAction
              onConfirm={(title) => {
                mutateSchedule({ kind: "insertTask", index: 0 });
                mutateSchedule({
                  kind: "editTask",
                  index: 0,
                  command: { kind: "setTitle", title },
                });
                if (belongsToElementId) {
                  mutateSchedule({
                    kind: "editTask",
                    index: 0,
                    command: {
                      kind: "setElement",
                      element_id: belongsToElementId,
                    },
                  });
                }
              }}
              placeholder={t("edit.schedule.task.typeNewTaskTitleHere")}
            />
          </div>
          {itemsWithSortId.map(({ sortId, originalIndex }) => {
            return (
              <React.Fragment key={sortId}>
                <SortableItem id={sortId} hidden={!isVisible(originalIndex)}>
                  {(dragHandle) => {
                    if (!isVisible(originalIndex)) {
                      return <></>;
                    }
                    return (
                      <Task
                        itemIndex={originalIndex}
                        dragHandle={dragHandle}
                        belongsToElementId={belongsToElementId}
                      />
                    );
                  }}
                </SortableItem>
              </React.Fragment>
            );
          })}
        </GlassCard>
      </SortableList>
    </>
  );
}
