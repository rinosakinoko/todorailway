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
import useFoldable from "./foldable";
import useSort from "./sort";
import SortableItem from "./sortableItem";

export interface OpenFoldState {
  isOpen: boolean;
  toggleFoldState: () => void;
}
export interface ItemData<T extends object> {
  item: T;
  index: number;
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}

export default function SortableList<T extends object>({
  children,
  items,
  getFoldableId,
  sortFn,
  buttons,
}: {
  children: (data: ItemData<T>) => React.ReactNode;
  items: T[];
  getFoldableId: (item: T) => string | undefined;
  sortFn: (
    { from, to }: { from: number; to: number },
    options: MutationCustomizeOptions,
  ) => Promise<void>;
  buttons: {
    pushNewItemButton: () => React.ReactNode;
    insertButton: (index: number) => React.ReactNode;
  };
}) {
  const {
    activateDrag,
    deactivateDrag,
    dragItemSortId,
    localItems,
    resetLocalItems,
    rollback,
    setLocalItemsOptimistically,
    isDragging,
  } = useSort(items);

  const { isOpen, toggleFoldState } = useFoldable(
    items,
    getFoldableId,
    isDragging,
  );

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
          {localItems.map((item, index) => {
            return (
              <React.Fragment key={item.id}>
                <hr />
                {buttons.insertButton(index)}
                <hr />
                <SortableItem key={item.id} id={item.id}>
                  {(handleProps) =>
                    children({
                      item: item.view,
                      index,
                      dragHandle: handleProps,
                      openFoldState: {
                        isOpen: isOpen(item.view),
                        toggleFoldState: () => toggleFoldState(item.view),
                      },
                    })
                  }
                </SortableItem>
              </React.Fragment>
            );
          })}
          <hr />
          {buttons.pushNewItemButton()}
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
                )?.view;
                if (!item) return null;
                const index = localItems.findIndex(
                  (i) => i.id === dragItemSortId,
                );
                return (
                  <SortableItem id={dragItemSortId} opacity={0.5}>
                    {(handleProps) =>
                      children({
                        item,
                        index,
                        dragHandle: handleProps,
                        openFoldState: {
                          isOpen: isOpen(item),
                          toggleFoldState: () => toggleFoldState(item),
                        },
                      })
                    }
                  </SortableItem>
                );
              })()
            : null}
        </DragOverlay>
      </DndContext>
    </>
  );
}
