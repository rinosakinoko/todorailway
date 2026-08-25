import { useShallow } from "zustand/shallow";
import { useScheduleEditInfo } from "../../infoStore";
import React, { useMemo } from "react";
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
import { TaskEditView } from "../..";

export default function TasksList({
  filter: taskFilter,
}: {
  filter?: (task: TaskEditView) => boolean;
}) {
  const taskIds = useScheduleEditInfo(
    useShallow((i) => i.view.tasks.map((v) => v.id)),
  );
  const visibleTaskOriginalIndices = useScheduleEditInfo(
    useShallow((i) =>
      i.view.tasks
        .filter((t) => (taskFilter ? taskFilter(t) : true))
        .map((_, index) => index),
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
              }}
              placeholder={t("edit.schedule.task.typeNewTaskTitleHere")}
            />
          </div>
          {itemsWithSortId.map(({ sortId, originalIndex }) => {
            if (!visibleTaskOriginalIndices.includes(originalIndex))
              return null;

            return (
              <React.Fragment key={sortId}>
                <SortableItem id={sortId} key={sortId}>
                  {(dragHandle) => (
                    <Task itemIndex={originalIndex} dragHandle={dragHandle} />
                  )}
                </SortableItem>
              </React.Fragment>
            );
          })}
        </GlassCard>
      </SortableList>
    </>
  );
}
