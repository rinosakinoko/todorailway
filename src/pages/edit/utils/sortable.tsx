import { arrayMove, SortableContext, useSortable } from "@dnd-kit/sortable";

import {
  closestCenter,
  DndContext,
  DragCancelEvent,
  DragEndEvent,
  DragOverlay,
  DragStartEvent,
} from "@dnd-kit/core";
import React, { useEffect, useMemo, useRef, useState } from "react";
import { CSS } from "@dnd-kit/utilities";
import { restrictToWindowEdges } from "@dnd-kit/modifiers";
import { MutationCustomizeOptions } from "../schedule";

interface ItemData<T extends object> {
  item: T;
  index: number;
}

export default function SortableList<T extends object>({
  children,
  items,
  sortFn,
  buttons,
}: {
  children: (data: ItemData<T>) => {
    header: React.ReactNode;
    sortableItem: React.ReactNode;
    insertButton: React.ReactNode;
  };
  items: T[];
  sortFn: (
    { from, to }: { from: number; to: number },
    options: MutationCustomizeOptions,
  ) => Promise<void>;
  buttons: {
    pushNewItemButton: () => React.ReactNode;
  };
}) {
  const idMapRef = React.useRef(new WeakMap<T, string>());

  // IDが重複しないよう、0, 1, 2... とカウントアップ
  // useRefなので、再レンダリングされても値は保持され、衝突の危険性がない
  const sequenceRef = React.useRef(0);

  // 「すでにあるIDを返す」か「新しいIDを発行して記憶する」かを判定する
  const getIdForItem = React.useCallback((item: T) => {
    if (!idMapRef.current.has(item)) {
      const id = `item-${sequenceRef.current++}`;
      idMapRef.current.set(item, id);
    }
    return idMapRef.current.get(item)!;
  }, []);
  const toLocal = React.useCallback(
    (items: T[]) => {
      return items.map((i) => ({ id: getIdForItem(i), view: i }));
    },
    [getIdForItem],
  );

  const [localItems, setLocalItems] = useState(() => toLocal(items));

  const [dragItemId, setDragItemId] = useState<string | null>(null);
  const isDragging = useRef(false);
  const activateDrag = (id: string) => {
    isDragging.current = true;
    setDragItemId(id);
  };
  const deactivateDrag = () => {
    isDragging.current = false;
    setDragItemId(null);
  };

  // views（元のデータ配列）が更新されたときだけ、新しい items 配列を作る
  useEffect(() => {
    if (isDragging.current) return; // ドラッグ中は更新しない
    setLocalItems(toLocal(items));
  }, [items, toLocal]);

  const prevItems = React.useRef<typeof localItems | null>(null);

  // ===================
  // ドラッグ操作のハンドラ
  // ===================
  const handleDragStart = ({ active }: DragStartEvent) => {
    activateDrag(String(active.id));
  };
  const handleDragCancel = React.useCallback(
    (_e: DragCancelEvent) => {
      deactivateDrag();
      setLocalItems(toLocal(items));
    },
    [items, toLocal],
  );
  const handleDragEnd = async ({ active, over }: DragEndEvent) => {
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

    const prev = localItems;
    const next = arrayMove(localItems, from, to);
    prevItems.current = prev;
    setLocalItems(next);

    try {
      // 終了時のdeactivateDragはfinallyで行うので、ここでは行わない
      await sortFn({ from, to }, undefined);
    } catch (error) {
      setLocalItems(prev);
    } finally {
      deactivateDrag();
    }
  };

  return (
    <>
      <DndContext
        collisionDetection={closestCenter}
        onDragStart={handleDragStart}
        onDragEnd={handleDragEnd}
        onDragCancel={handleDragCancel}
        autoScroll={{
          enabled: true,
        }}
        modifiers={[restrictToWindowEdges]} // 際限なくスクロールしてしまうのを防ぐ
      >
        <SortableContext
          items={useMemo(() => localItems.map(({ id }) => id), [localItems])}
        >
          {localItems.map((item, index) => {
            const components = children({ item: item.view, index });
            return (
              <React.Fragment key={item.id}>
                <hr />
                {components.insertButton}
                <hr />
                <SortableItem
                  key={item.id}
                  id={item.id}
                  header={components.header}
                  shouldFold={!!dragItemId}
                >
                  {components.sortableItem}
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
          {dragItemId
            ? (() => {
                const components = children({
                  item: localItems.find((i) => i.id === dragItemId)?.view as T,
                  index: localItems.findIndex((i) => i.id === dragItemId),
                });
                return (
                  <SortableItem
                    id={dragItemId}
                    opacity={0.5}
                    header={components.header}
                    shouldFold={true}
                  >
                    {components.sortableItem}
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
  header,
  id,
  opacity = 0,
  shouldFold = false,
}: {
  children: React.ReactNode;
  header?: React.ReactNode;
  id: string;
  opacity?: number;
  shouldFold?: boolean;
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
      <div className="flex">
        {/* 学習メモ: フォーカスが当たる要素にすることで、アクセシビリティ向上 */}
        <button {...attributes} {...listeners} style={handleStyle}>
          ⣿
        </button>
        {header}
      </div>
      <div>{shouldFold || children}</div>
    </div>
  );
}
