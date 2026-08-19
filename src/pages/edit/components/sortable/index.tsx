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
import useLocalizedSort from "./sort";
import SortableItem from "./sortableItem";
import { createPortal } from "react-dom";
import { DeepReadonly } from "../../../../utils/customUtilityTypes";

export interface ItemData<T extends object> {
  draggableItems: ReturnType<typeof useLocalizedSort<T>>["localItems"];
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
  draggingOverlayChildren: (item: DeepReadonly<T>) => React.ReactNode;
  items: DeepReadonly<T[]>;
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
  } = useLocalizedSort(items);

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
        {/*
        親要素に transform（translate や scale）、will-change、position: fixed / absolute、あるいは Shadcn UI や MUI などのモーダル・ダイアログコンポーネントが使われていると、dnd-kit は親要素の歪んだ座標系をベースに計算してしまい、位置が著しくズレる。
        そのため、React の createPortal を使って、<DragOverlay> の DOM レンダリング位置を強制的に document.body 直下に移動させることで、親のCSSの悪影響を完全に断ち切る
        */}
        {createPortal(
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
          </DragOverlay>,
          document.body,
        )}
      </DndContext>
    </>
  );
}
