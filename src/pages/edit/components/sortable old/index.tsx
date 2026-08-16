import { arrayMove, SortableContext } from "@dnd-kit/sortable";

import {
  closestCenter,
  DndContext,
  DragCancelEvent,
  DragEndEvent,
  DragOverlay,
  DragStartEvent,
} from "@dnd-kit/core";
import React, { useMemo } from "react";

import { restrictToWindowEdges } from "@dnd-kit/modifiers";
import { MutationCustomizeOptions } from "../../schedule";
import useSort from "./sort";
import SortableItem from "./sortableItem";

export interface OpenFoldState {
  isOpen: boolean;
  toggleFoldState: () => void;
}
export interface ItemData<T extends object> {
  item: T;
  index: number;
  sortItemId: string;
  isAnyoneDragging: boolean;
}
export { SortableItem };

export function SortableList<T extends object>({
  children,
  tailChildren,
  draggingOverlayChildren,
  items,
  sortFn,
}: {
  children: (data: ItemData<T>) => React.ReactNode;
  tailChildren?: React.ReactNode;
  draggingOverlayChildren?: (data: ItemData<T>) => React.ReactNode;
  items: T[];

  sortFn: (
    { from, to }: { from: number; to: number },
    options: MutationCustomizeOptions,
  ) => Promise<void>;
}) {
  const {
    activateDrag,
    deactivateDrag,
    dragItemSortId,
    localItems,
    resetLocalItems,
    rollback,
    setLocalItemsOptimistically,
    isDragging: isAnyoneDragging,
  } = useSort(items);

  // -------------------------->>
  // ドラッグ操作のハンドラ
  // -------------------------->>
  const handler = {
    onDragStart: ({ active }: DragStartEvent) => {
      activateDrag(String(active.id));
    },
    onDragCancel: React.useCallback(
      (_e: DragCancelEvent) => {
        deactivateDrag();
        resetLocalItems();
      },
      [resetLocalItems, deactivateDrag],
    ),
    onDragEnd: async ({ active, over }: DragEndEvent) => {
      if (!over || active.id === over.id) {
        // 移動がない、または外側にドロップしたら終了
        deactivateDrag();
        return;
      }

      const from = localItems.findIndex((item) => item.id === active.id);
      const to = localItems.findIndex((item) => item.id === over.id);
      if (from < 0 || to < 0) {
        deactivateDrag();
        return;
      }

      const next = arrayMove(localItems, from, to);
      setLocalItemsOptimistically(next);

      try {
        // 終了時のdeactivateDragはfinallyで行うので、ここでは行わない
        await sortFn({ from, to }, undefined);
      } catch (error) {
        rollback();
      } finally {
        deactivateDrag();
      }
    },
  };
  // <<--------------------------
  // ドラッグ操作のハンドラ
  // <<--------------------------

  return (
    <>
      <DndContext
        collisionDetection={closestCenter}
        {...handler}
        autoScroll={{
          enabled: true,
        }}
        modifiers={[restrictToWindowEdges]} // 際限なくスクロールしてしまうのを防ぐ
      >
        <SortableContext
          items={useMemo(() => localItems.map(({ id }) => id), [localItems])}
        >
          {localItems.map((i, index) => {
            return (
              <React.Fragment key={i.id}>
                {children({
                  item: i.item,
                  index,
                  sortItemId: i.id,
                  isAnyoneDragging,
                })}
              </React.Fragment>
            );
          })}
          {tailChildren}
        </SortableContext>
        <DragOverlay
          dropAnimation={{
            duration: 200,
            easing: "cubic-bezier(0.25, 1, 0.5, 1)",
          }}
        >
          {dragItemSortId
            ? (() => {
                const item = localItems.find(
                  (i) => i.id === dragItemSortId,
                )?.item;
                if (!item) return null;
                const index = localItems.findIndex(
                  (i) => i.id === dragItemSortId,
                );
                return draggingOverlayChildren?.({
                  item,
                  index,
                  sortItemId: dragItemSortId,
                  isAnyoneDragging,
                });
              })()
            : null}
        </DragOverlay>
      </DndContext>
    </>
  );
}
