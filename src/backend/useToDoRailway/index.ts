import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  DispatchCommandForm,
  EditCommandForm,
  OperationCommandForm,
} from "../../bindings/contracts";
import { toApiError } from "../../utils/error";
import { useBackend } from "..";

import { toastError } from "../../utils/toast";
import { debugPrinter } from "../../devtools/debugPrinter";
import { useMemo } from "react";

export const useToDoRailway = () => {
  const backend = useBackend();
  const queryClient = useQueryClient();

  const opInfoQuery = useQuery({
    queryKey: ["operationInfo"],
    queryFn: () => {
      debugPrinter?.log("[🌐useToDoRailway]: fetch operationInfo");
      return backend.getOperationInfo();
    },
  });

  const operationMutation = useMutation({
    mutationFn: (command: OperationCommandForm) =>
      backend.applyOperationCommand(command),
    onMutate: async () => {
      // 進行中の通信があればキャンセル（競合防止）
      // 楽観的更新を行う前に、古いデータの取得通信を止めて競合を防いでいる
      await queryClient.cancelQueries({ queryKey: ["operationInfo"] });
    },
    onSuccess: (result) => {
      // invalidateQueriesではなく、mutateの結果を直接setQueryDataで反映させる
      // よってonSettleでのinvalidateQueriesは使用しない
      queryClient.setQueryData(["operationInfo"], result);
    },
    onError(e) {
      queryClient.invalidateQueries({ queryKey: ["operationInfo"] });
      const apiError = toApiError(e);
      toastError("Error : " + apiError.details);
    },
  });

  const dispatchMutation = useMutation({
    mutationFn: (command: DispatchCommandForm) =>
      backend.applyDispatchCommand(command),
    onMutate: async () => {
      await queryClient.cancelQueries({ queryKey: ["operationInfo"] });
    },
    onSuccess: (result) => {
      queryClient.setQueryData(["operationInfo"], result);
    },
    onError(e) {
      queryClient.invalidateQueries({ queryKey: ["operationInfo"] });
      const apiError = toApiError(e);
      toastError("Error : " + apiError.details);
    },
  });

  const editMutation = useMutation({
    mutationFn: (command: EditCommandForm) => backend.applyEditCommand(command),
    onMutate: async () => {
      debugPrinter?.log("[🌐editMutation]: fetch operationInfo");
      await queryClient.cancelQueries({ queryKey: ["operationInfo"] });
    },
    onSuccess: (result) => {
      queryClient.setQueryData(["operationInfo"], result);
    },
    onError(e) {
      queryClient.invalidateQueries({ queryKey: ["operationInfo"] });
      const apiError = toApiError(e);
      toastError("Error : " + apiError.details);
    },
  });

  const todorailwayDatabase = useMemo(() => {
    return {
      fetchScheduleList: async () => {
        return backend.applyScheduleDatabaseCommand({
          kind: "fetchAllAvailable",
        });
      },
      fetchTemplateScheduleList: async () => {
        return backend.applyTemplateScheduleDatabaseCommand({
          kind: "fetchAll",
        });
      },
      fetchTemplateTrainPathList: async () => {
        return backend.applyTemplateTrainPathDatabaseCommand({
          kind: "fetchAll",
        });
      },
      fetchDraftScheduleList: async () => {
        return backend.applyDraftScheduleDatabaseCommand({
          kind: "fetchAll",
        });
      },
      fetchDraftTemplateScheduleList: async () => {
        return backend.applyDraftTemplateScheduleDatabaseCommand({
          kind: "fetchAll",
        });
      },
      fetchDraftTemplateTrainPathList: async () => {
        return backend.applyDraftTemplateTrainPathDatabaseCommand({
          kind: "fetchAll",
        });
      },
      fetchSchedule: async (scheduleId: string) => {
        return backend.loadSchedule(scheduleId);
      },
      fetchDraftSchedule: async (draftScheduleId: string) => {
        return backend.loadDraftSchedule(draftScheduleId);
      },
      fetchTemplateTrainPath: async (templateTrainPathId: string) => {
        return backend.loadTemplateTrainPath(templateTrainPathId);
      },
      fetchDraftTemplateTrainPath: async (draftTemplateTrainPathId: string) => {
        return backend.loadDraftTemplateTrainPath(draftTemplateTrainPathId);
      },
      fetchExecutionMetaVec: async (
        searchStartUtcString: string,
        searchEndtcString: string,
      ) => {
        return backend.loadExecutionMetaVec(
          searchStartUtcString,
          searchEndtcString,
        );
      },
      fetchExecutionByScheduleId: async (
        scheduleId: string,
        scheduleVersion?: number,
      ) => {
        return backend.loadExecutionByScheduleId(scheduleId, scheduleVersion);
      },
      fetchExecutionByExecutionId: async (executionId: string) => {
        return backend.loadExecutionByExecutionId(executionId);
      },
    };
  }, [backend]);

  const mutTodorailwayDatabase = useMemo(() => {
    return {
      deleteTemplateSchedule: async (templateScheduleId: string) => {
        return backend.applyTemplateScheduleDatabaseCommand({
          kind: "delete",
          template_schedule_id: templateScheduleId,
        });
      },
      deleteTemplateTrainPath: async (templateTrainPathId: string) => {
        return backend.applyTemplateTrainPathDatabaseCommand({
          kind: "delete",
          template_train_path_id: templateTrainPathId,
        });
      },
      deleteDraftSchedule: async (draftScheduleId: string) => {
        return backend.applyDraftScheduleDatabaseCommand({
          kind: "delete",
          draft_schedule_id: draftScheduleId,
        });
      },
      deleteDraftTemplateSchedule: async (draftTemplateScheduleId: string) => {
        return backend.applyDraftTemplateScheduleDatabaseCommand({
          kind: "delete",
          draft_template_schedule_id: draftTemplateScheduleId,
        });
      },
      deleteDraftTemplateTrainPath: async (
        draftTemplateTrainPathId: string,
      ) => {
        return backend.applyDraftTemplateTrainPathDatabaseCommand({
          kind: "delete",
          draft_template_train_path_id: draftTemplateTrainPathId,
        });
      },
    };
  }, [backend]);

  return {
    opInfo: opInfoQuery.data,
    operationMutation,
    dispatchMutation,
    editMutation,
    todorailwayDatabase,
    mutTodorailwayDatabase,

    isLoading: opInfoQuery.isPending,
    fetchOpInfoFailed: opInfoQuery.isError,
    opInfoFetchError: opInfoQuery.error ? toApiError(opInfoQuery.error) : null,
  };
};
export type OperationMutation = ReturnType<
  typeof useToDoRailway
>["operationMutation"];
export type DispatchMutation = ReturnType<
  typeof useToDoRailway
>["dispatchMutation"];
export type EditMutation = ReturnType<typeof useToDoRailway>["editMutation"];
