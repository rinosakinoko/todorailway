import { useCallback, useEffect, useState } from "react";
import { useToDoRailway } from "./useToDoRailway";

export function useScheduleList() {
  return useDatabaseItem(useCallback((db) => db.fetchScheduleList(), []));
}

export function useTemplateTrainPathList() {
  return useDatabaseItem(
    useCallback((db) => db.fetchTemplateTrainPathList(), []),
  );
}

export function useDraftScheduleList() {
  return useDatabaseItem(useCallback((db) => db.fetchDraftScheduleList(), []));
}

export function useDraftTemplateTrainPathList() {
  return useDatabaseItem(
    useCallback((db) => db.fetchDraftTemplateTrainPathList(), []),
  );
}
export function useScheduleView(scheduleId: string) {
  return useDatabaseItem(
    useCallback((db) => db.fetchSchedule(scheduleId), [scheduleId]),
  );
}

export function useDraftScheduleView(draftScheduleId: string) {
  return useDatabaseItem(
    useCallback(
      (db) => db.fetchDraftSchedule(draftScheduleId),
      [draftScheduleId],
    ),
  );
}

export function useTemplateTrainPathView(templateTrainPathId: string) {
  return useDatabaseItem(
    useCallback(
      (db) => db.fetchTemplateTrainPath(templateTrainPathId),
      [templateTrainPathId],
    ),
  );
}

export function useDraftTemplateTrainPathView(
  draftTemplateTrainPathId: string,
) {
  return useDatabaseItem(
    useCallback(
      (db) => db.fetchDraftTemplateTrainPath(draftTemplateTrainPathId),
      [draftTemplateTrainPathId],
    ),
  );
}

export function useExecutionMetaVec(
  searchStartUtcString: string,
  searchEndtcString: string,
) {
  return useDatabaseItem(
    useCallback(
      (db) => db.fetchExecutionMetaVec(searchStartUtcString, searchEndtcString),
      [searchStartUtcString, searchEndtcString],
    ),
  );
}

export function useExecutionByScheduleId(
  scheduleId: string,
  scheduleVersion?: number,
) {
  return useDatabaseItem(
    useCallback(
      (db) => db.fetchExecutionByScheduleId(scheduleId, scheduleVersion),
      [scheduleId, scheduleVersion],
    ),
  );
}

export function useExecutionByExecutionId(executionId: string) {
  return useDatabaseItem(
    useCallback(
      (db) => db.fetchExecutionByExecutionId(executionId),
      [executionId],
    ),
  );
}

type ToDoRailwayDatabase = ReturnType<
  typeof useToDoRailway
>["todorailwayDatabase"];
type ItemType = Awaited<
  ReturnType<ToDoRailwayDatabase[keyof ToDoRailwayDatabase]>
>;
function useDatabaseItem<T extends ItemType>(
  f: (_db: ToDoRailwayDatabase) => Promise<T>,
) {
  const { todorailwayDatabase } = useToDoRailway();
  const [item, setItem] = useState<T | "loading" | "error">("loading");

  // 学習メモ：useEffectの第一引数に直接asyncは使えないため、一旦切り出す
  const fetchItem = useCallback(async () => {
    try {
      const item = await f(todorailwayDatabase);
      setItem(item);
    } catch (error) {
      console.error("データ取得失敗:", error);
      setItem("error");
    }
  }, [f, todorailwayDatabase]);

  useEffect(() => {
    fetchItem();
  }, [fetchItem]);

  return { item, refetch: fetchItem };
}
