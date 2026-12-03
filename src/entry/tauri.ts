import { invoke } from "@tauri-apps/api/core";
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

  async loadSchedule(scheduleId: string): Promise<ScheduleView> {
    return invokeWithApiErrorHandling<ScheduleView>("load_schedule", {
      scheduleId,
      commandId: crypto.randomUUID(),
      traceId: this.traceId,
    });
  }

  async loadDraftSchedule(draftScheduleId: string): Promise<DraftScheduleView> {
    return invokeWithApiErrorHandling<DraftScheduleView>(
      "load_draft_schedule",
      {
        draftScheduleId,
        commandId: crypto.randomUUID(),
        traceId: this.traceId,
      },
    );
  }
  async loadTemplateTrainPath(
    templateTrainPathId: string,
  ): Promise<TemplateTrainPathView> {
    return invokeWithApiErrorHandling<TemplateTrainPathView>(
      "load_template_train_path",
      {
        templateTrainPathId,
        commandId: crypto.randomUUID(),
        traceId: this.traceId,
      },
    );
  }

  async loadDraftTemplateTrainPath(
    draftTemplateTrainPathId: string,
  ): Promise<DraftTemplateTrainPathView> {
    return invokeWithApiErrorHandling<DraftTemplateTrainPathView>(
      "load_draft_template_train_path",
      {
        draftTemplateTrainPathId,
        commandId: crypto.randomUUID(),
        traceId: this.traceId,
      },
    );
  }

  async loadExecutionMetaVec(
    searchStartUtc: string,
    searchEndUtc: string,
  ): Promise<[ScheduleExecutionView, ScheduleView][]> {
    return invokeWithApiErrorHandling<[ScheduleExecutionView, ScheduleView][]>(
      "load_execution_meta_vec",
      {
        searchStartUtc,
        searchEndUtc,
        commandId: crypto.randomUUID(),
        traceId: this.traceId,
      },
    );
  }

  async loadExecutionByScheduleId(
    scheduleId: string,
    scheduleVersion?: number,
  ): Promise<ScheduleAndExecution | null> {
    return invokeWithApiErrorHandling<ScheduleAndExecution | null>(
      "load_execution_by_schedule_id",
      {
        scheduleId,
        scheduleVersion,
        commandId: crypto.randomUUID(),
        traceId: this.traceId,
      },
    );
  }

  async loadExecutionByExecutionId(
    executionId: string,
  ): Promise<
    [ScheduleExecutionView, ScheduleExecutionEvent[], ScheduleView] | null
  > {
    return invokeWithApiErrorHandling<
      [ScheduleExecutionView, ScheduleExecutionEvent[], ScheduleView] | null
    >("load_execution_by_execution_id", {
      executionId,
      commandId: crypto.randomUUID(),
      traceId: this.traceId,
    });
  }
}

const invokeWithApiErrorHandling = async <T>(
  command: string,
  args?: Parameters<typeof invoke>[1],
): Promise<T> => {
  return invoke<T>(command, args).catch((e) => {
    const apiError = toApiError(e);
    debugPrinter?.error(`Error invoking command "${command}":`, apiError);
    throw apiError;
  });
};

bootstrapApp({ backend: new TauriBackend() });
