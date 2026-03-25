import { invoke } from "@tauri-apps/api/core";
import {
  ActionExecutionStatus,
  ActionForm,
  OperationInfo,
  PendingTaskCompletionStatus,
} from "../bindings/contracts";
import { listen } from "@tauri-apps/api/event";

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
  action_from_form: (form: ActionForm) => Promise<ActionExecutionStatus>;
  get_operation_info: () => Promise<OperationInfo>;
  listen_pending_task_completed: (
    onCompleted: (info: OperationInfo) => void,
  ) => void; // TODO: これはまだ実装してない
};

// TODO: エラーハンドリングをちゃんとする。トースト通知とか検討して。
class TauriBackend implements TodorailwayBackend {
  async action_from_form(form: ActionForm): Promise<ActionExecutionStatus> {
    try {
      const result = await invoke<ActionExecutionStatus>("action_from_form", {
        form,
      });
      console.log("Action executed, result:", result);
      return result;
    } catch (error) {
      // TODO:エラー処理仮実装
      // ここでエラーを適切に処理する。例えば、ApiErrorの内容に応じてユーザーに通知するなど。
      console.error("Error invoking action_from_form:", error);
      throw error; // 必要に応じて、呼び出し元にエラーを伝える
    }
  }

  async get_operation_info(): Promise<OperationInfo> {
    return await invoke<OperationInfo>("get_operation_info");
  }

  async listen_pending_task_completed(
    onCompleted: (info: OperationInfo) => void,
  ) {
    const unlisten = await listen<PendingTaskCompletionStatus>(
      "pending_task_completed",
      (event) => {
        const result = event.payload;
        if (result.status === "ready") {
          console.log(result);
          onCompleted(result.operation_info);
        } else {
          console.log(result);
        }
      },
    );
    return unlisten; // これを呼び出すとリスナーが解除される
  }
}
// class WebBackend implements TodorailwayBackend {}
