import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  DispatchCommandForm,
  EditCommandForm,
  OperationCommandForm,
} from "../../bindings/contracts";
import { toApiError } from "../../utils/error";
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
    onMutate: async () => {
      await queryClient.cancelQueries({ queryKey: ["operationInfo"] });
    },
    onSuccess: (result) => {
      queryClient.setQueryData(["operationInfo"], result);
    },
    onSettled() {
      queryClient.invalidateQueries({ queryKey: ["operationInfo"] });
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
    onSettled() {
      queryClient.invalidateQueries({ queryKey: ["operationInfo"] });
    },
  });

  const editMutation = useMutation({
    mutationFn: (command: EditCommandForm) => backend.applyEditCommand(command),
    onMutate: async () => {
      await queryClient.cancelQueries({ queryKey: ["operationInfo"] });
    },
    onSuccess: (result) => {
      queryClient.setQueryData(["operationInfo"], result);
      console.log("Edit command applied successfully:", result);
    },
    onError: (error) => {
      console.error("Error applying edit command:", error);
    },
    onSettled() {
      queryClient.invalidateQueries({ queryKey: ["operationInfo"] });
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
