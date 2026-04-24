import { invoke } from "@tauri-apps/api/core";
import {
  ActionExecutionStatus,
  ActionForm,
  DatabaseInitStatus,
  OperationInfo,
  PendingTaskCompletionStatus,
  TaskInfo,
} from "../bindings/contracts";
import { TodorailwayBackend } from "./todorailwayBackend";
import { debugPrinter } from "../devtools/debugPrinter";
import { listen } from "@tauri-apps/api/event";

// TODO: エラーハンドリングをちゃんとする。トースト通知とか検討して。
export class TauriBackend implements TodorailwayBackend {
  constructor() {}
  async actionFromForm(form: ActionForm): Promise<ActionExecutionStatus> {
    try {
      const result = await invoke<ActionExecutionStatus>("action_from_form", {
        form,
      });
      return result;
    } catch (error) {
      // TODO:エラー処理仮実装
      // ここでエラーを適切に処理する。例えば、ApiErrorの内容に応じてユーザーに通知するなど。
      debugPrinter?.error("Error invoking action_from_form:", error);
      throw error; // 必要に応じて、呼び出し元にエラーを伝える
    }
  }

  async getOperationInfo(): Promise<OperationInfo> {
    try {
      return await invoke<OperationInfo>("get_operation_info");
    } catch (error) {
      debugPrinter?.error("operationInfo取得失敗", error);
      throw error;
    }
  }
  async getPendingTasksInfo(): Promise<TaskInfo[]> {
    try {
      return await invoke<TaskInfo[]>("get_pending_tasks_info");
    } catch (error) {
      debugPrinter?.error("pendingTasksInfo取得失敗", error);
      throw error;
    }
  }
  async checkJobCompletion(
    jobId: string,
  ): Promise<PendingTaskCompletionStatus> {
    try {
      return await invoke<PendingTaskCompletionStatus>("check_job_completion", {
        jobId,
      });
    } catch (e) {
      throw new Error("ポーリングに失敗しました");
    }
  }

  async listenPendingTaskCompleted(
    onCompleted: (result: PendingTaskCompletionStatus) => void,
  ) {
    debugPrinter?.log("Setting up listener for pending_task_completed");
    const unlisten = await listen<PendingTaskCompletionStatus>(
      "pending_task_completed",
      (event) => {
        debugPrinter?.log("event received", event.payload);

        onCompleted(event.payload);
      },
    );
    return unlisten; // これを呼び出すとリスナーが解除される
  }

  async getDatabaseInitStatus(): Promise<DatabaseInitStatus> {
    const initStatus = await invoke<DatabaseInitStatus>(
      "get_database_init_status",
    );
    return initStatus;
  }
}
// class WebBackend implements TodorailwayBackend {}
