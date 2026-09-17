import { useEffect, useState } from "react";
import { useToDoRailway } from "./useToDoRailway";

export function useScheduleList() {
  return useList((db) => db.fetchScheduleList());
}

export function useTemplateTrainPathList() {
  return useList((db) => db.fetchTemplateTrainPathList());
}

export function useDraftScheduleList() {
  return useList((db) => db.fetchDraftScheduleList());
}

export function useDraftTemplateTrainPathList() {
  return useList((db) => db.fetchDraftTemplateTrainPathList());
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

  useEffect(() => {
    // 学習メモ：useEffectの第一引数に直接asyncは使えないため、中で関数を定義する
    const fetchList = async () => {
      try {
        const list = await f(todorailwayDatabase);
        setList(list);
      } catch (error) {
        console.error("データ取得失敗:", error);
        setList("error");
      }
    };

    fetchList();
  }, []); // 学習メモ：空の配列を指定すると初回マウント時のみ実行される

  return { list };
}
