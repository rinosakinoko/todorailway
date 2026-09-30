import { invoke } from "@tauri-apps/api/core";
import {
  DispatchCommandForm,
  DraftScheduleDatabaseCommandForm,
  DraftScheduleList,
  DraftTemplateScheduleDatabaseCommandForm,
  DraftTemplateScheduleList,
  DraftTemplateTrainPathDatabaseCommandForm,
  DraftTemplateTrainPathList,
  EditCommandForm,
  OperationCommandForm,
  OperationInfo,
  ScheduleDatabaseCommandForm,
  ScheduleList,
  TemplateScheduleDatabaseCommandForm,
  TemplateScheduleList,
  TemplateTrainPathDatabaseCommandForm,
  TemplateTrainPathList,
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

  async applyScheduleDatabaseCommand(
    cmd: ScheduleDatabaseCommandForm,
  ): Promise<ScheduleList> {
    return invokeWithApiErrorHandling<ScheduleList>(
      "apply_schedule_database_command",
      {
        command: cmd,
        commandId: crypto.randomUUID(),
        traceId: this.traceId,
      },
    );
  }

  async applyTemplateScheduleDatabaseCommand(
    cmd: TemplateScheduleDatabaseCommandForm,
  ): Promise<TemplateScheduleList> {
    return invokeWithApiErrorHandling<TemplateScheduleList>(
      "apply_template_schedule_database_command",
      {
        command: cmd,
        commandId: crypto.randomUUID(),
        traceId: this.traceId,
      },
    );
  }

  async applyTemplateTrainPathDatabaseCommand(
    cmd: TemplateTrainPathDatabaseCommandForm,
  ): Promise<TemplateTrainPathList> {
    return invokeWithApiErrorHandling<TemplateTrainPathList>(
      "apply_template_train_path_database_command",
      {
        command: cmd,
        commandId: crypto.randomUUID(),
        traceId: this.traceId,
      },
    );
  }

  async applyDraftScheduleDatabaseCommand(
    cmd: DraftScheduleDatabaseCommandForm,
  ): Promise<DraftScheduleList> {
    return invokeWithApiErrorHandling<DraftScheduleList>(
      "apply_draft_schedule_database_command",
      {
        command: cmd,
        commandId: crypto.randomUUID(),
        traceId: this.traceId,
      },
    );
  }

  async applyDraftTemplateScheduleDatabaseCommand(
    cmd: DraftTemplateScheduleDatabaseCommandForm,
  ): Promise<DraftTemplateScheduleList> {
    return invokeWithApiErrorHandling<DraftTemplateScheduleList>(
      "apply_draft_template_schedule_database_command",
      {
        command: cmd,
        commandId: crypto.randomUUID(),
        traceId: this.traceId,
      },
    );
  }

  async applyDraftTemplateTrainPathDatabaseCommand(
    cmd: DraftTemplateTrainPathDatabaseCommandForm,
  ): Promise<DraftTemplateTrainPathList> {
    return invokeWithApiErrorHandling<DraftTemplateTrainPathList>(
      "apply_draft_template_train_path_database_command",
      {
        command: cmd,
        commandId: crypto.randomUUID(),
        traceId: this.traceId,
      },
    );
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
