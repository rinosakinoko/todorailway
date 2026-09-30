import { useShallow } from "zustand/shallow";
import { useScheduleEditInfo } from "../../infoStore";
import { useCallback, useMemo } from "react";
import { SortableList } from "../../../components";
import {
  DummyDragHandle,
  SortableItem,
  useLocalizedSort,
} from "../../../components/sortable";

import { Task } from "./TaskItem";
import { Plus } from "lucide-react";
import { TextInputWithAction } from "../../../components/inlineEditor";
import { t } from "i18next";

export default function TasksList({
  taskOwnerElemId: ownerElemId,
  belongsOnly,
}: {
  taskOwnerElemId?: string;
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
            // ownerElemIdが指定されていれば、指定されたidを持つタスクのみを対象
            // 指定されていなければ、どこにも属していないタスクのみを対象
            if (typeof ownerElemId === "string") {
              return v.elementId === ownerElemId ? index : undefined;
            } else {
              return v.elementId === null ? index : undefined;
            }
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
  const visibleItems = itemsWithSortId.filter((item) =>
    isVisible(item.originalIndex),
  );

  return (
    <>
      <article className="flex w-full flex-col gap-2.5">
        <nav className="flex flex-row items-center justify-start gap-2.5 rounded-lg bg-gray-700 p-3">
          <Plus size={20} />
          <TextInputWithAction
            onConfirm={(title) => {
              mutateSchedule({
                kind: "insertTask",
                index: 0,
                title,
                element_id: ownerElemId,
              });
            }}
            placeholder={t("edit.schedule.task.typeNewTaskTitleHere")}
          />
        </nav>
        <section className="flex max-h-full flex-col gap-2.5">
          <SortableList
            itemsWithSortId={itemsWithSortId}
            itemFilter={(item) => isVisible(item.originalIndex)}
            sortFn={sortFn}
            sortController={sortController}
            draggingOverlayChildren={
              <Task
                taskId={
                  itemsWithSortId.find((i) => i.sortId === draggingItemSortId)
                    ?.item.id || ""
                }
                dragHandle={<DummyDragHandle />}
                belongsToElementId={ownerElemId}
              />
            }
          >
            {visibleItems.map(({ sortId, item: { id } }) => {
              return (
                <SortableItem id={sortId} key={sortId}>
                  {(dragHandle) => {
                    return (
                      <Task
                        taskId={id}
                        dragHandle={dragHandle}
                        belongsToElementId={ownerElemId}
                      />
                    );
                  }}
                </SortableItem>
              );
            })}
          </SortableList>
        </section>
      </article>
    </>
  );
}
