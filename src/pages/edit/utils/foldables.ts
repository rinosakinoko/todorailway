import { useCallback, useMemo, useState } from "react";
import { DeepReadonly } from "../../../utils/customUtilityTypes";
export interface OpenFoldState {
  isOpen: boolean;
  toggleFoldState: () => void;
}
/**
 * @param items
 * @param getIdForFoldableItem
 * idを返さないものは、常に開いている状態と扱われる
 * @returns
 */
export default function useFoldables<T extends string>(
  items: DeepReadonly<T[]>,
) {
  const [closeMap, setCloseMap] = useState<Record<string, boolean>>({});

  //  関数の参照が変わっても影響を受けないよう、ID一覧の抽出を最適化
  // 画面に表示されていないアイテムの管理データが closeMap に残っていても、JavaScriptのメモリ上は数件〜数百件程度であれば実害はない。むしろ、useEffect で状態を同期させるコスト（追加のレンダリング）の方が大きいため、ここでは useMemo で最適化するだけに留める
  const existingIds = useMemo(() => {
    const ids = new Set<string>();
    for (const item of items) {
      ids.add(item);
    }
    return ids;
  }, [items]);

  //  toggleFoldStateをuseCallbackでメモ化
  const toggleFoldState = useCallback(
    (item: DeepReadonly<T>) => {
      setCloseMap((prev) => {
        // 存在しないIDの場合は状態を更新しない
        if (!existingIds.has(item)) return prev;
        return { ...prev, [item]: !prev[item] };
      });
    },
    [existingIds],
  );

  //  isOpenの判定。存在しないIDやforceCloseAllの場合は即座に制御
  const isOpen = useCallback(
    (item: DeepReadonly<T>) => {
      if (!item) return true; // IDがないものは常に開く
      if (!existingIds.has(item)) return true; // 存在しない(IDがない)ものは常に開く
      return !closeMap[item];
    },
    [closeMap, existingIds],
  );

  return { isOpen, toggleFoldState };
}
