import { useState, useEffect, useRef, useCallback } from "react";
import { DeepReadonly } from "../../../../utils/customUtilityTypes";

export default function useLocalizedSort<T extends object>(
  items: DeepReadonly<T[]>,
) {
  // -------------------------->>
  // アイテムのSort用ID管理
  // -------------------------->>
  const sortIdMapRef = useRef(new WeakMap<DeepReadonly<T>, string>());
  // IDが重複しないよう、0, 1, 2... とカウントアップ
  // useRefなので、再レンダリングされても値は保持され、衝突の危険性がない
  const sequenceRef = useRef(0);

  // 「すでにあるIDを返す」か「新しいIDを発行して記憶する」かを判定する
  const getSortId = useCallback((item: DeepReadonly<T>) => {
    if (!sortIdMapRef.current.has(item)) {
      const id = `item-${sequenceRef.current++}`;
      sortIdMapRef.current.set(item, id);
    }
    return sortIdMapRef.current.get(item)!;
  }, []);
  const toLocal = useCallback(
    (items: DeepReadonly<T[]>) => {
      return items.map((i) => ({ sortId: getSortId(i), item: i }));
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
  const prevItems = useRef<typeof localItems | null>(null);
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
