import { invoke } from "@tauri-apps/api/core";
import {
  ActionExecutionStatus,
  ActionForm,
  ApiError,
  OperationInfo,
  PendingTaskCompletionStatus,
} from "../bindings/contracts";
import { TodorailwayBackend } from "./todorailwayBackend";
import { debugPrinter } from "../devtools/debugPrinter";
import { listen, UnlistenFn } from "@tauri-apps/api/event";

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
    return await invoke<OperationInfo>("get_operation_info");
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

  async listenDatabaseInitialization(
    onReady: () => void,
    onError: (error: ApiError) => void,
  ) {
    const readyUnlisten = await listen("db:ready", onReady);
    const errorUnlisten = await listen<ApiError>("db:error", (e) =>
      onError(e.payload),
    );
    const unlistens: [UnlistenFn, UnlistenFn] = [readyUnlisten, errorUnlisten];
    return unlistens;
  }
}
// class WebBackend implements TodorailwayBackend {}
