import { invoke } from "@tauri-apps/api/core";
import {
  DispatchCommandForm,
  OperationCommandForm,
  OperationInfo,
} from "../bindings/contracts";
import { toApiError, TodorailwayBackend } from "./todorailwayBackend";
import { debugPrinter } from "../devtools/debugPrinter";

// TODO: エラーハンドリングをちゃんとする。トースト通知とか検討して。
export class TauriBackend implements TodorailwayBackend {
  private traceId: string;
  constructor() {
    this.traceId = crypto.randomUUID();
  }
  async applyOperationCommand(
    cmd: OperationCommandForm,
  ): Promise<OperationInfo> {
    return invokeWithApiErrorHandling<OperationInfo>(
      "apply_operation_command",
      {
        command: cmd,
        commandId: crypto.randomUUID(),
        traceId: this.traceId,
      },
    );
  }
  async applyDispatchCommand(cmd: DispatchCommandForm): Promise<OperationInfo> {
    return invokeWithApiErrorHandling<OperationInfo>("apply_dispatch_command", {
      command: cmd,
      commandId: crypto.randomUUID(),
      traceId: this.traceId,
    });
  }
  async getOperationInfo(): Promise<OperationInfo> {
    return invokeWithApiErrorHandling<OperationInfo>("get_operation_info", {
      commandId: crypto.randomUUID(),
      traceId: this.traceId,
    });
  }
}

const invokeWithApiErrorHandling = async <T>(
  command: string,
  args?: any,
): Promise<T> => {
  return invoke<T>(command, args).catch((e) => {
    const apiError = toApiError(e);
    debugPrinter?.error(`Error invoking command "${command}":`, apiError);
    throw apiError;
  });
};
