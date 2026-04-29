import {
  ActionExecutionStatus,
  ActionForm,
  DatabaseInitStatus,
  OperationInfo,
  PendingTaskCompletionStatus,
  TaskInfo,
} from "../bindings/contracts";

export type UnlistenFn = () => void;

// ActionKindごとに、対応する処理を定義するインターフェース
export type TodorailwayBackend = {
  actionFromForm: (form: ActionForm) => Promise<ActionExecutionStatus>;
  getOperationInfo: () => Promise<OperationInfo>;
  getPendingTasksInfo: () => Promise<TaskInfo[]>;
  checkJobCompletion: (jobId: string) => Promise<PendingTaskCompletionStatus>;
  listenPendingTaskCompleted: (
    onCompleted: (result: PendingTaskCompletionStatus) => void,
  ) => Promise<UnlistenFn>;
  getDatabaseInitStatus: () => Promise<DatabaseInitStatus>;
};
