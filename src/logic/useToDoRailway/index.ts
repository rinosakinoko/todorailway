import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useBackend } from "../../api/BackendContext";
import {
  DispatchCommandForm,
  OperationCommandForm,
} from "../../bindings/contracts";
import { toApiError } from "../../api/todorailwayBackend";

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
    },
  });

  const dispatchMutation = useMutation({
    mutationFn: (command: DispatchCommandForm) =>
      backend.applyDispatchCommand(command),
    onSuccess: (result) => {
      queryClient.setQueryData(["operationInfo"], result);
    },
  });

  return {
    opInfo: opInfoQuery.data,
    operationMutation,
    dispatchMutation,

    isLoading: opInfoQuery.isPending,
    isError: opInfoQuery.isError,
    error: opInfoQuery.error ? toApiError(opInfoQuery.error) : null,
  };
};

export type DispatchMutation = ReturnType<
  typeof useToDoRailway
>["dispatchMutation"];
export type OperationMutation = ReturnType<
  typeof useToDoRailway
>["operationMutation"];
