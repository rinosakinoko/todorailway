import {
  SortableContext,
  useSortable,
  verticalListSortingStrategy,
} from "@dnd-kit/sortable";

import {
  closestCenter,
  DndContext,
  DragEndEvent,
  PointerSensor,
  useSensor,
  useSensors,
} from "@dnd-kit/core";
import React from "react";
import { CSS } from "@dnd-kit/utilities";

export default function SortableList<T extends {}>({
  childComponent,
  items,
  sortFn,
  buttons,
}: {
  childComponent: (props: { item: T; index: number }) => React.ReactNode;
  items: T[];
  sortFn: ({ from, to }: { from: number; to: number }) => void;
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
  const getIdForView = (view: T) => {
    const map = idMapRef.current;
    let id = map.get(view);
    if (!id) {
      id = `item-${sequenceRef.current++}`;
      map.set(view, id);
    }
    return id;
  };

  // views（元のデータ配列）が更新されたときだけ、新しい items 配列を作る
  const itemsWithId = React.useMemo(
    () => items.map((v) => ({ id: getIdForView(v), view: v })),
    [items],
  );

  const handleDragEnd = ({ active, over }: DragEndEvent) => {
    if (!over || active.id === over.id) return; // 移動がない、または外側にドロップしたら終了
    const from = itemsWithId.findIndex((item) => item.id === active.id);
    const to = itemsWithId.findIndex((item) => item.id === over.id);
    if (from < 0 || to < 0) return;
    if (active.id !== over?.id) {
      sortFn({ from, to });
    }
  };
  const sensors = useSensors(
    useSensor(PointerSensor, {
      activationConstraint: {
        distance: 5, // 5px 以上マウスを動かしたらドラッグを開始する（クリックと誤爆を防ぐ）（この設定がないと、テキストボックスへの入力ができなくなる）
      },
    }),
  );

  return (
    <>
      <DndContext
        collisionDetection={closestCenter}
        onDragEnd={handleDragEnd}
        sensors={sensors}
      >
        <SortableContext
          items={itemsWithId.map((item) => item.id)}
          strategy={verticalListSortingStrategy}
        >
          {itemsWithId.map((item, index) => (
            <React.Fragment key={item.id}>
              <hr />
              {buttons.insertNewItemButton({ index })}
              <hr />
              <SortableItem key={item.id} id={item.id}>
                {childComponent({ item: item.view, index })}
                {buttons.deleteItemButton({ index })}
              </SortableItem>
            </React.Fragment>
          ))}
          <hr />
          {buttons.pushNewItemButton()}
        </SortableContext>
      </DndContext>
    </>
  );
}
function SortableItem({
  children,
  id,
}: {
  children: React.ReactNode;
  id: string;
}) {
  const {
    attributes,
    listeners,
    setNodeRef,
    transform,
    transition,
    isDragging,
  } = useSortable({ id });
  const style = {
    transform: CSS.Transform.toString(transform),
    transition,
    opacity: isDragging ? 0.5 : 1,
    cursor: isDragging ? "grabbing" : "grab",
  };
  return (
    <div ref={setNodeRef} {...attributes} {...listeners} style={style}>
      {children}
    </div>
  );
}
