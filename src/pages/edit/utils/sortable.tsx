import { arrayMove, SortableContext, useSortable } from "@dnd-kit/sortable";

import {
  closestCenter,
  DndContext,
  DragCancelEvent,
  DragEndEvent,
  DragOverlay,
  DragStartEvent,
} from "@dnd-kit/core";
import React, {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { CSS } from "@dnd-kit/utilities";
import { restrictToWindowEdges } from "@dnd-kit/modifiers";
import { MutationCustomizeOptions } from "../schedule";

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
                        isOpen: isOpen(item.id),
                        toggleFoldState: () => toggleFoldState(item.id),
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
                          isOpen: isOpen(dragItemSortId),
                          toggleFoldState: () =>
                            toggleFoldState(dragItemSortId),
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
function SortableItem({
  children,
  id,
  opacity,
}: {
  children: (dragHandle: React.ReactNode) => React.ReactNode;
  id: string;
  opacity?: number;
}) {
  const {
    attributes,
    listeners,
    setNodeRef,
    transform,
    transition,
    isDragging,
  } = useSortable({
    id,
    transition: { easing: "cubic-bezier(0.25, 1, 0.5, 1)", duration: 200 },
  });

  const handleStyle = {
    cursor: isDragging ? "grabbing" : "grab",
    marginRight: "12px",
    padding: "4px",
  };
  const sortableItemStyle = {
    opacity: opacity ? opacity : isDragging ? 0 : 1,
    transform: CSS.Transform.toString(transform),
    transition,
  };
  return (
    <div ref={setNodeRef} style={sortableItemStyle}>
      {children(
        <button {...attributes} {...listeners} style={handleStyle}>
          ⣿
        </button>,
      )}
    </div>
  );
}

function useSort<T extends object>(items: T[]) {
  // -------------------------->>
  // アイテムのSort用ID管理
  // -------------------------->>
  const sortIdMapRef = React.useRef(new WeakMap<T, string>());
  // IDが重複しないよう、0, 1, 2... とカウントアップ
  // useRefなので、再レンダリングされても値は保持され、衝突の危険性がない
  const sequenceRef = React.useRef(0);

  // 「すでにあるIDを返す」か「新しいIDを発行して記憶する」かを判定する
  const getSortId = React.useCallback((item: T) => {
    if (!sortIdMapRef.current.has(item)) {
      const id = `item-${sequenceRef.current++}`;
      sortIdMapRef.current.set(item, id);
    }
    return sortIdMapRef.current.get(item)!;
  }, []);
  const toLocal = React.useCallback(
    (items: T[]) => {
      return items.map((i) => ({ id: getSortId(i), view: i }));
    },
    [getSortId],
  );
  // <<--------------------------
  // アイテムのSort用ID管理
  // <<--------------------------

  // -------------------------->>
  // Sort情報
  // -------------------------->>
  const [localItems, setLocalItems] = useState(() => toLocal(items));
  const [dragItemSortId, setDragItemSortId] = useState<string | null>(null);
  const isDragging = useRef(false);
  const activateDrag = (id: string) => {
    isDragging.current = true;
    setDragItemSortId(id);
  };
  const deactivateDrag = () => {
    isDragging.current = false;
    setDragItemSortId(null);
  };
  // <<--------------------------
  // Sort情報
  // <<--------------------------

  // 元のデータ配列が更新されたとき、新しい localItems 配列を作る
  useEffect(() => {
    if (isDragging.current) return; // ドラッグ中は更新しない
    setLocalItems(toLocal(items));
  }, [items, toLocal]);
  // ロールバック用
  const prevItems = React.useRef<typeof localItems | null>(null);
  const setLocalItemsOptimistically = (next: typeof localItems) => {
    prevItems.current = localItems;
    setLocalItems(next);
  };
  const rollback = () => {
    if (prevItems.current) {
      setLocalItems(prevItems.current);
    }
  };
  const resetLocalItems = () => {
    setLocalItems(toLocal(items));
  };
  return {
    localItems,
    dragItemSortId,

    activateDrag,
    deactivateDrag,

    setLocalItemsOptimistically,
    rollback,
    resetLocalItems,

    // 再描画のために useRef ではなく useState を使う
    isDragging: !!dragItemSortId,
  };
}

/**
 * @param items
 * @param getIdForFoldableItem
 * idを返さないものは、常に開いている状態と扱われる
 * @returns
 */
function useFoldable<T extends object>(
  items: T[],
  getIdForFoldableItem: (item: T) => string | undefined,
  forceCloseAll: boolean,
) {
  const [closeMap, setCloseMap] = useState<Record<string, boolean>>({});

  const existingIds = React.useMemo(() => {
    return new Set(
      items.map(getIdForFoldableItem).filter((id): id is string => !!id),
    );
  }, [items, getIdForFoldableItem]);

  // 不要キー削除
  useEffect(() => {
    setCloseMap((prev) => {
      let changed = false;
      const next: Record<string, boolean> = {};
      for (const [id, isClosed] of Object.entries(prev)) {
        if (existingIds.has(id)) next[id] = isClosed;
        else changed = true;
      }
      return changed ? next : prev;
    });
  }, [existingIds]);

  // 初期値は開いている状態
  // toggleFoldStateが呼ばれたら閉じる状態にして、id保存
  // idが保存されていないもの = 初期値 = 開いている状態
  const toggleFoldState = (id: string) => {
    setCloseMap((prev) => ({ ...prev, [id]: !prev[id] }));
  };

  const isOpen = useCallback(
    (id: string) => {
      if (forceCloseAll) return false;
      // isClosedをisOpenに変換して返す
      // closeMap[id] = undefined の場合はfalse -> !false = true となるので、初期値は開いている状態になる
      return !closeMap[id];
    },
    [closeMap, forceCloseAll],
  );
  return { isOpen, toggleFoldState };
}
