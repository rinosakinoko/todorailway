import React, { createContext, useContext } from "react";

import { DeepReadonly } from "../utils/customUtilityTypes";
import {
  DispatchCommandForm,
  DraftScheduleDatabaseCommandForm,
  DraftScheduleList,
  DraftScheduleView,
  DraftTemplateScheduleDatabaseCommandForm,
  DraftTemplateScheduleList,
  DraftTemplateTrainPathDatabaseCommandForm,
  DraftTemplateTrainPathList,
  DraftTemplateTrainPathView,
  EditCommandForm,
  OperationCommandForm,
  OperationInfo,
  ScheduleAndExecution,
  ScheduleDatabaseCommandForm,
  ScheduleExecutionEvent,
  ScheduleExecutionView,
  ScheduleList,
  ScheduleView,
  TemplateScheduleDatabaseCommandForm,
  TemplateScheduleList,
  TemplateTrainPathDatabaseCommandForm,
  TemplateTrainPathList,
  TemplateTrainPathView,
} from "../bindings/contracts";
import {
  MutationCache,
  QueryClient,
  QueryClientProvider,
} from "@tanstack/react-query";
import { toApiError } from "../utils/error";
import {
  useDraftScheduleList,
  useDraftTemplateTrainPathList,
  useScheduleList,
  useTemplateTrainPathList,
} from "./fetchData";
export {
  useScheduleList,
  useDraftScheduleList,
  useDraftTemplateTrainPathList,
  useTemplateTrainPathList,
};

// backendをReact Contextで提供するためのコード
const BackendContext = createContext<DeepReadonly<TodorailwayBackend> | null>(
  null,
);

export const useBackend = (): DeepReadonly<TodorailwayBackend> => {
  const backend = useContext(BackendContext);
  if (!backend)
    throw new Error(
      "useBackend must be used within TodorailwayBackendProvider",
    );
  return backend;
};

export function TodorailwayBackendProvider({
  children,
  backend,
}: {
  children: React.ReactNode;
  backend: TodorailwayBackend;
}) {
  /*
学習メモ：
QueryClient はアプリ起動時に1回だけ生成
その 同じインスタンスを QueryClientProvider に渡す
子孫コンポーネントは useQueryClient() で取得
*/
  const queryClient = new QueryClient({
    mutationCache: new MutationCache({
      onMutate: async () => {
        // 進行中の通信があればキャンセル（競合防止）
        // 楽観的更新を行う前に、古いデータの取得通信を止めて競合を防いでいる
        await queryClient.cancelQueries({ queryKey: ["operationInfo"] });
      },
      onError(e) {
        queryClient.invalidateQueries({ queryKey: ["operationInfo"] });
        const apiError = toApiError(e);
        throw new Error("Error catched by mutation: " + String(apiError));
      },
    }),
  });
  return (
    <BackendContext.Provider value={backend}>
      <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
    </BackendContext.Provider>
  );
}

export type TodorailwayBackend = {
  applyOperationCommand: (
    _command: OperationCommandForm,
  ) => Promise<OperationInfo>;
  applyDispatchCommand: (
    _command: DispatchCommandForm,
  ) => Promise<OperationInfo>;
  applyEditCommand: (_command: EditCommandForm) => Promise<OperationInfo>;
  getOperationInfo: () => Promise<OperationInfo>;
  applyScheduleDatabaseCommand: (
    _command: ScheduleDatabaseCommandForm,
  ) => Promise<ScheduleList>;
  applyTemplateScheduleDatabaseCommand: (
    _command: TemplateScheduleDatabaseCommandForm,
  ) => Promise<TemplateScheduleList>;
  applyTemplateTrainPathDatabaseCommand: (
    _command: TemplateTrainPathDatabaseCommandForm,
  ) => Promise<TemplateTrainPathList>;
  applyDraftScheduleDatabaseCommand: (
    _command: DraftScheduleDatabaseCommandForm,
  ) => Promise<DraftScheduleList>;
  applyDraftTemplateScheduleDatabaseCommand: (
    _command: DraftTemplateScheduleDatabaseCommandForm,
  ) => Promise<DraftTemplateScheduleList>;
  applyDraftTemplateTrainPathDatabaseCommand: (
    _command: DraftTemplateTrainPathDatabaseCommandForm,
  ) => Promise<DraftTemplateTrainPathList>;
  loadSchedule: (_scheduleId: string) => Promise<ScheduleView>;
  loadDraftSchedule: (_draftScheduleId: string) => Promise<DraftScheduleView>;
  loadTemplateTrainPath: (
    _templateTrainPathId: string,
  ) => Promise<TemplateTrainPathView>;
  loadDraftTemplateTrainPath: (
    _draftTemplateTrainPathId: string,
  ) => Promise<DraftTemplateTrainPathView>;
  loadExecutionMetaVec: (
    _searchStartUtcString: string,
    _searchEndtcString: string,
  ) => Promise<[ScheduleExecutionView, ScheduleView][]>;
  loadExecutionByScheduleId: (
    _scheduleId: string,
    _scheduleVersion?: number,
  ) => Promise<ScheduleAndExecution | null>;
  loadExecutionByExecutionId: (
    _executionId: string,
  ) => Promise<
    [ScheduleExecutionView, ScheduleExecutionEvent[], ScheduleView] | null
  >;
};
