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
  draggableItems: ReturnType<typeof useSort<T>>["localItems"];
  isAnyoneDragging: boolean;
}
export { SortableItem };

export function SortableList<T extends object>({
  children,
  draggingOverlayChildren,
  items,
  sortFn,
}: {
  children: (data: ItemData<T>) => React.ReactNode;
  draggingOverlayChildren: (item: T) => React.ReactNode;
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

      const from = localItems.findIndex((item) => item.sortId === active.id);
      const to = localItems.findIndex((item) => item.sortId === over.id);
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
          items={useMemo(() => localItems.map((i) => i.sortId), [localItems])}
        >
          {children({ draggableItems: localItems, isAnyoneDragging })}
        </SortableContext>
        <DragOverlay
          dropAnimation={{
            duration: 200,
            easing: "cubic-bezier(0.25, 1, 0.5, 1)",
          }}
        >
          {dragItemSortId &&
            draggingOverlayChildren(
              localItems.find((i) => i.sortId === dragItemSortId)!.item,
            )}
        </DragOverlay>
      </DndContext>
    </>
  );
}
