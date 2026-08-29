import {
  DndContext,
  DragCancelEvent,
  DragEndEvent,
  DragOverlay,
  DragStartEvent,
  closestCenter,
} from "@dnd-kit/core";
import { MutationCustomizeOptions } from "../../schedule";
import useLocalizedSort, { SortController } from "./useLocalizedSort";
import React, { useCallback, useMemo } from "react";
import { arrayMove, SortableContext } from "@dnd-kit/sortable";
import { createPortal } from "react-dom";
import { restrictToWindowEdges } from "@dnd-kit/modifiers";

type LocalItem<T extends object> = ReturnType<
  typeof useLocalizedSort<T>
>["sortableLocalItems"];

export function SortableList<T extends object>({
  children,
  draggingOverlayChildren,
  itemsWithSortId,
  itemFilter,
  sortController: {
    activateDrag,
    deactivateDrag,
    resetLocalItems,
    rollback,
    setLocalItemsOptimistically,
  },
  sortFn,
}: {
  children: React.ReactNode;
  draggingOverlayChildren: React.ReactNode;
  itemsWithSortId: LocalItem<T>;
  itemFilter?: (item: LocalItem<T>[number]) => boolean;
  sortController: SortController<T>;
  sortFn: (
    { from, to }: { from: number; to: number },
    options: MutationCustomizeOptions,
  ) => Promise<void>;
}) {
  // -------------------------->>
  // ドラッグ操作のハンドラ
  // -------------------------->>
  const handler = {
    onDragStart: useCallback(
      ({ active }: DragStartEvent) => {
        activateDrag(String(active.id));
      },
      [activateDrag],
    ),
    onDragCancel: useCallback(
      (_e: DragCancelEvent) => {
        deactivateDrag();
        resetLocalItems();
      },
      [resetLocalItems, deactivateDrag],
    ),
    onDragEnd: useCallback(
      async ({ active, over }: DragEndEvent) => {
        if (!over || active.id === over.id) {
          // 移動がない、または外側にドロップしたら終了
          deactivateDrag();
          return;
        }

        const from = itemsWithSortId.findIndex(
          (item) => item.sortId === active.id,
        );
        const to = itemsWithSortId.findIndex((item) => item.sortId === over.id);
        if (from < 0 || to < 0) {
          deactivateDrag();
          return;
        }

        const next = arrayMove(itemsWithSortId, from, to);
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
      [sortFn, setLocalItemsOptimistically, rollback, deactivateDrag],
    ),
  };
  // <<--------------------------
  // ドラッグ操作のハンドラ
  // <<--------------------------

  // DragEndのindexは元の配列から算出しつつ、表示するアイテムは絞り込んだもののみを表示する
  const visibleItemsWithSortId = useMemo(() => {
    if (!itemFilter) return itemsWithSortId;
    return itemsWithSortId.filter((i) => itemFilter(i));
  }, [itemsWithSortId, itemFilter]);

  const visibleItemsId = useMemo(
    () => visibleItemsWithSortId.map((i) => i.sortId),
    [visibleItemsWithSortId],
  );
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
        <SortableContext items={visibleItemsId}>{children}</SortableContext>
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
            className="opacity-50"
          >
            {draggingOverlayChildren}
          </DragOverlay>,
          document.body,
        )}
      </DndContext>
    </>
  );
}
