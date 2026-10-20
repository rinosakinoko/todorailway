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

  const makeItemsWithSortId = useCallback(
    (items: DeepReadonly<T[]>) => {
      return items.map((i, index) => ({
        sortId: getSortId(i),
        item: i,
        originalIndex: index,
      }));
    },
    [getSortId],
  );
  // <<--------------------------
  // アイテムのSort用ID管理
  // <<--------------------------

  // -------------------------->>
  // Sort情報
  // -------------------------->>
  const [sortableLocalItems, setSortableLocalItems] = useState(() =>
    makeItemsWithSortId(items),
  );
  const [draggingItemSortId, setDraggingItemSortId] = useState<string | null>(
    null,
  );
  const isDragging = useRef(false);
  const activateDrag = (id: string) => {
    isDragging.current = true;
    setDraggingItemSortId(id);
  };
  const deactivateDrag = () => {
    isDragging.current = false;
    setDraggingItemSortId(null);
  };
  // <<--------------------------
  // Sort情報
  // <<--------------------------

  // 元のデータ配列が更新されたとき、新しい localItems 配列を作る
  useEffect(() => {
    if (isDragging.current) return; // ドラッグ中は更新しない
    setSortableLocalItems(makeItemsWithSortId(items));
  }, [items, makeItemsWithSortId]);
  // ロールバック用
  const prevItems = useRef<typeof sortableLocalItems | null>(null);
  const setLocalItemsOptimistically = (next: typeof sortableLocalItems) => {
    prevItems.current = sortableLocalItems;
    setSortableLocalItems(next);
  };
  const rollback = () => {
    if (prevItems.current) {
      // コピーを渡すことで、レンダリングを強制する
      setSortableLocalItems([...prevItems.current]);
    }
  };
  const resetLocalItems = () => {
    setSortableLocalItems(makeItemsWithSortId(items));
  };
  return {
    sortController: {
      activateDrag,
      deactivateDrag,

      setLocalItemsOptimistically,
      rollback,
      resetLocalItems,
    },
    sortableLocalItems,
    draggingItemSortId,

    // 再描画のために useRef ではなく useState を使う
    isAnyoneDragging: !!draggingItemSortId,
  };
}
export type SortController<T extends object> = DeepReadonly<
  ReturnType<typeof useLocalizedSort<T>>["sortController"]
>;
