import { useCallback, useEffect, useState } from "react";
import { useToDoRailway } from "./useToDoRailway";

export function useScheduleList() {
  return useList(useCallback((db) => db.fetchScheduleList(), []));
}

export function useTemplateTrainPathList() {
  return useList(useCallback((db) => db.fetchTemplateTrainPathList(), []));
}

export function useDraftScheduleList() {
  return useList(useCallback((db) => db.fetchDraftScheduleList(), []));
}

export function useDraftTemplateTrainPathList() {
  return useList(useCallback((db) => db.fetchDraftTemplateTrainPathList(), []));
}

type ToDoRailwayDatabase = ReturnType<
  typeof useToDoRailway
>["todorailwayDatabase"];
type ListType = Awaited<
  ReturnType<ToDoRailwayDatabase[keyof ToDoRailwayDatabase]>
>;
function useList<T extends ListType>(
  f: (db: ToDoRailwayDatabase) => Promise<T>,
) {
  const { todorailwayDatabase } = useToDoRailway();
  const [list, setList] = useState<T | "loading" | "error">("loading");

  // 学習メモ：useEffectの第一引数に直接asyncは使えないため、一旦切り出す
  const fetchList = useCallback(async () => {
    try {
      const list = await f(todorailwayDatabase);
      setList(list);
    } catch (error) {
      console.error("データ取得失敗:", error);
      setList("error");
    }
  }, [f, todorailwayDatabase]);

  useEffect(() => {
    fetchList();
  }, [fetchList]);

  return { list, refetch: fetchList };
}
