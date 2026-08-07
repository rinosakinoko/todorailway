import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  DispatchCommandForm,
  EditCommandForm,
  OperationCommandForm,
} from "../../bindings/contracts";
import {
  intoErrApiResult,
  intoOkApiResult,
  toApiError,
} from "../../utils/error";
import { useBackend } from "..";

export const useToDoRailway = () => {
  const backend = useBackend();
  const queryClient = useQueryClient();

  const opInfoQuery = useQuery({
    queryKey: ["operationInfo"],
    queryFn: () => backend.getOperationInfo(),
  });

  const operationMutation = useMutation({
    mutationFn: (command: OperationCommandForm) =>
      backend.applyOperationCommand(command),
    onSuccess: (result) => {
      queryClient.setQueryData(["operationInfo"], result);
      return intoOkApiResult(result);
    },
    onError: (e) => {
      queryClient.invalidateQueries({ queryKey: ["operationInfo"] });
      return intoErrApiResult(toApiError(e));
    },
  });

  const dispatchMutation = useMutation({
    mutationFn: (command: DispatchCommandForm) =>
      backend.applyDispatchCommand(command),
    onSuccess: (result) => {
      queryClient.setQueryData(["operationInfo"], result);
      return intoOkApiResult(result);
    },
    onError: (e) => {
      queryClient.invalidateQueries({ queryKey: ["operationInfo"] });
      return intoErrApiResult(toApiError(e));
    },
  });

  const editMutation = useMutation({
    mutationFn: (command: EditCommandForm) => backend.applyEditCommand(command),
    onSuccess: (result) => {
      queryClient.setQueryData(["operationInfo"], result);
      return intoOkApiResult(result);
    },
    onError: (e) => {
      queryClient.invalidateQueries({ queryKey: ["operationInfo"] });
      return intoErrApiResult(toApiError(e));
    },
  });

  return {
    opInfo: opInfoQuery.data,
    operationMutation,
    dispatchMutation,
    editMutation,

    isLoading: opInfoQuery.isPending,
    isError: opInfoQuery.isError,
    error: opInfoQuery.error ? toApiError(opInfoQuery.error) : null,
  };
};
export type OperationMutation = ReturnType<
  typeof useToDoRailway
>["operationMutation"];
export type DispatchMutation = ReturnType<
  typeof useToDoRailway
>["dispatchMutation"];
export type EditMutation = ReturnType<typeof useToDoRailway>["editMutation"];
