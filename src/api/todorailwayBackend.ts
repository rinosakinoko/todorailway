import {
  ActionExecutionStatus,
  ActionForm,
  ApiError,
  DatabaseInitStatus,
  OperationInfo,
  PendingTaskCompletionStatus,
} from "../bindings/contracts";

export type UnlistenFn = () => void;

// ActionKindごとに、対応する処理を定義するインターフェース
export type TodorailwayBackend = {
  actionFromForm: (form: ActionForm) => Promise<ActionExecutionStatus>;
  getOperationInfo: () => Promise<OperationInfo>;
  checkJobCompletion: (jobId: string) => Promise<PendingTaskCompletionStatus>;
  listenPendingTaskCompleted: (
    onCompleted: (result: PendingTaskCompletionStatus) => void,
  ) => Promise<UnlistenFn>;
  listenDatabaseInitialization: (
    onReady: () => void,
    onError: (error: ApiError) => void,
  ) => Promise<[UnlistenFn, UnlistenFn]>;
  getDatabaseInitStatus: () => Promise<DatabaseInitStatus>;
};
