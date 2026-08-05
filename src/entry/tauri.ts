import { invoke } from "@tauri-apps/api/core";
import {
  DispatchCommandForm,
  EditCommandForm,
  OperationCommandForm,
  OperationInfo,
} from "../bindings/contracts";
import { bootstrapApp } from ".";
import { debugPrinter } from "../devtools/debugPrinter";
import { toApiError } from "../utils/error";
import { TodorailwayBackend } from "../backend";

class TauriBackend implements TodorailwayBackend {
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
  async applyEditCommand(cmd: EditCommandForm): Promise<OperationInfo> {
    return invokeWithApiErrorHandling<OperationInfo>("apply_edit_command", {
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

bootstrapApp({ backend: new TauriBackend() });
