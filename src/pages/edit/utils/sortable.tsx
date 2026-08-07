import { arrayMove, SortableContext, useSortable } from "@dnd-kit/sortable";

import {
  closestCenter,
  DndContext,
  DragEndEvent,
  DragOverlay,
  DragStartEvent,
} from "@dnd-kit/core";
import React, { useEffect, useMemo, useState } from "react";
import { CSS } from "@dnd-kit/utilities";
import { restrictToWindowEdges } from "@dnd-kit/modifiers";
import { MutationCustomizeOptions } from "../schedule";

export default function SortableList<T extends object>({
  childComponent,
  items,
  sortFn,
  buttons,
}: {
  childComponent: (props: { item: T; index: number }) => {
    children: React.ReactNode;
    header?: React.ReactNode;
  };
  items: T[];
  sortFn: (
    { from, to }: { from: number; to: number },
    options: MutationCustomizeOptions,
  ) => void;
  buttons: {
    pushNewItemButton: () => React.ReactNode;
    insertNewItemButton: (props: { index: number }) => React.ReactNode;
    deleteItemButton: (props: { index: number }) => React.ReactNode;
  };
}) {
  const idMapRef = React.useRef(new WeakMap<T, string>());

  // IDが重複しないよう、0, 1, 2... とカウントアップ
  // useRefなので、再レンダリングされても値は保持され、衝突の危険性がない
  const sequenceRef = React.useRef(0);

  // 「すでにあるIDを返す」か「新しいIDを発行して記憶する」かを判定する
  const getIdForView = (item: T) => {
    const map = idMapRef.current;
    let id = map.get(item);
    if (!id) {
      id = `item-${sequenceRef.current++}`;
      map.set(item, id);
    }
    return id;
  };
  const [localItems, setLocalItems] = useState(() =>
    items.map((i) => ({ id: getIdForView(i), view: i })),
  );

  // views（元のデータ配列）が更新されたときだけ、新しい items 配列を作る
  useEffect(
    () => setLocalItems(items.map((i) => ({ id: getIdForView(i), view: i }))),
    [items],
  );

  const [activeId, setActiveId] = useState<string | null>(null);

  const handleDragStart = ({ active }: DragStartEvent) => {
    setActiveId(String(active.id));
  };
  const handleDragEnd = ({ active, over }: DragEndEvent) => {
    if (!over || active.id === over.id) return; // 移動がない、または外側にドロップしたら終了
    const from = localItems.findIndex((item) => item.id === active.id);
    const to = localItems.findIndex((item) => item.id === over.id);
    if (from < 0 || to < 0) return;
    setLocalItems((prev) => arrayMove(prev, from, to));
    setActiveId(null);
    if (active.id !== over?.id) {
      sortFn({ from, to: to }, undefined);
    }
  };

  return (
    <>
      <DndContext
        collisionDetection={closestCenter}
        onDragStart={handleDragStart}
        onDragEnd={handleDragEnd}
        autoScroll={{
          enabled: true,
        }}
        modifiers={[restrictToWindowEdges]} // 際限なくスクロールしてしまうのを防ぐ
      >
        <SortableContext
          items={useMemo(() => localItems.map(({ id }) => id), [localItems])}
        >
          {localItems.map((item, index) => {
            const { children, header } = childComponent({
              item: item.view,
              index,
            });
            return (
              <React.Fragment key={item.id}>
                <hr />
                {buttons.insertNewItemButton({ index })}
                <hr />
                <SortableItem key={item.id} id={item.id} header={header}>
                  {children}
                  {buttons.deleteItemButton({ index })}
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
          {activeId
            ? (() => {
                const { children, header } = childComponent({
                  item: localItems.find((i) => i.id === activeId)?.view as T,
                  index: localItems.findIndex((i) => i.id === activeId),
                });
                return (
                  <SortableItem id={activeId} opacity={0.5} header={header}>
                    {children}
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
}: {
  children: React.ReactNode;
  header?: React.ReactNode;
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
      <div>
        {/* 学習メモ: フォーカスが当たる要素にすることで、アクセシビリティ向上 */}
        <button {...attributes} {...listeners} style={handleStyle}>
          ⣿
        </button>
        {header}
      </div>
      <div>{children}</div>
    </div>
  );
}
