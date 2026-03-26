import { invoke } from "@tauri-apps/api/core";
import {
  ActionExecutionStatus,
  ActionForm,
  OperationInfo,
  PendingTaskCompletionStatus,
} from "../bindings/contracts";
import { listen } from "@tauri-apps/api/event";
import { debugPrinter } from "../devtools/debugPrinter";

export type UnlistenFn = () => void;
// シングルトンパターンを採用しています。
export class TodorailwayHandler {
  private static instance: TodorailwayHandler;
  private _backend: TodorailwayBackend = new TauriBackend();

  private constructor() {
    this._backend = new TauriBackend();
    // web版の実装ができたら、環境に応じて切り替える
    // const isTauri = !!(window as any).__TAURI_INTERNALS__;
    // this.backend = isTauri ? new TauriBackend() : new WebBackend();
  }

  public static getInstance(): TodorailwayHandler {
    if (!TodorailwayHandler.instance) {
      TodorailwayHandler.instance = new TodorailwayHandler();
    }
    return TodorailwayHandler.instance;
  }
  public get backend() {
    return this._backend;
  }
}

// ActionKindごとに、対応する処理を定義するインターフェース
type TodorailwayBackend = {
  actionFromForm: (form: ActionForm) => Promise<ActionExecutionStatus>;
  getOperationInfo: () => Promise<OperationInfo>;
  checkJobCompletion: (jobId: string) => Promise<PendingTaskCompletionStatus>;
  listenPendingTaskCompleted: (
    onCompleted: (result: PendingTaskCompletionStatus) => void,
  ) => Promise<UnlistenFn>; // TODO: これはまだ実装してない
};

// TODO: エラーハンドリングをちゃんとする。トースト通知とか検討して。
class TauriBackend implements TodorailwayBackend {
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
    return await invoke<PendingTaskCompletionStatus>("check_job_completion", {
      jobId,
    });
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
}
// class WebBackend implements TodorailwayBackend {}
