import {
  useMutation,
  UseMutationResult,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";
import { TodorailwayHandler } from "../api/todorailwayBackend";
import {
  ActionCommandSpec,
  ActionExecutionStatus,
  ActionKind,
} from "../bindings/contracts";
import { handleAction } from "./RunDisplayParts/handleAction";

const fetchOperationInfo = async () => {
  return await TodorailwayHandler.getInstance().backend.get_operation_info();
};

const availableActionsToButtons = (
  actionMutation: UseMutationResult<
    ActionExecutionStatus,
    Error,
    ActionKind,
    unknown
  >,
  availableActions: ActionCommandSpec[],
) => {
  return availableActions.map((spec) => (
    <button key={spec.kind} onClick={() => actionMutation.mutate(spec.kind)}>
      {spec.kind}
    </button>
  ));
};

export function RunDisplay() {
  const { isPending, isError, data, error } = useQuery({
    queryKey: ["operationInfo"],
    queryFn: fetchOperationInfo,
  });

  // 学習メモ：Appで作ったqueryClientをここで使う。
  const queryClient = useQueryClient();

  const actionMutation = useMutation({
    mutationFn: handleAction,
    onSuccess: (actionExecutionStatus) => {
      if (actionExecutionStatus.status === "ready") {
        queryClient.setQueryData(
          ["operationInfo"],
          actionExecutionStatus.operation_info,
        );
        return;
      } else if (actionExecutionStatus.status === "pending") {
        TodorailwayHandler.getInstance().backend.listen_pending_task_completed(
          (info) => {
            queryClient.setQueryData(["operationInfo"], info);
          },
        );
        return;
      } else {
        // ここに来るのは、ActionExecutionStatusの新しいvariantが追加されたときなど、想定外のケースのみ。
        console.error(
          "Unexpected action execution status:",
          actionExecutionStatus,
        );
      }
    },
    onError: (error) => {
      queryClient.invalidateQueries({ queryKey: ["operationInfo"] });
      console.error("Error executing action:", error);
    },
  });

  return (
    <div>
      <h1>Run Display</h1>
      {isPending && <p>Loading...</p>}
      {isError && <p>Error: {error.message}</p>}
      {data && availableActionsToButtons(actionMutation, data.availableActions)}
      {data && <p>{JSON.stringify(data)}</p>}
    </div>
  );
}
