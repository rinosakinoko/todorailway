import { useMutation, useQueryClient } from "@tanstack/react-query";
import {
  ActionCommandSpec,
  ActionExecutionStatus,
  ActionKind,
  ApiError,
} from "../../../bindings/contracts";
import { SetStateAction } from "react";
import { debugPrinter } from "../../../devtools/debugPrinter";

export default function AvailableActionButtons({
  handlers,
  availableActions,
  pendingJobExists,
}: {
  handlers: {
    handleAction: (action: ActionKind) => Promise<ActionExecutionStatus>;
    setPendingJobId: (value: SetStateAction<string | null>) => void;
    setPendingError: (value: SetStateAction<ApiError | null>) => void;
  };
  availableActions: ActionCommandSpec[];
  pendingJobExists: boolean;
}) {
  const { handleAction, setPendingJobId, setPendingError } = handlers;

  const queryClient = useQueryClient();

  const actionMutation = useMutation({
    mutationFn: handleAction,
    onSuccess: (actionExecutionStatus) => {
      debugPrinter?.log("mutation result", actionExecutionStatus);
      // 即時対応できるもの
      if (actionExecutionStatus.status === "ready") {
        queryClient.setQueryData(
          ["operationInfo"],
          actionExecutionStatus.operationInfo,
        );
        setPendingError(null);
        return;
      }

      // 遅延反映のもの(主にI/Oが関わるもの)
      // PendingJobIdをセットすることで、上記useEffectが発動するようにしている
      if (actionExecutionStatus.status === "pending") {
        setPendingJobId(actionExecutionStatus.jobId);
        setPendingError(null);
        return;
      }
    },
  });
  return (
    <>
      {availableActions.map((spec) => (
        <button
          key={spec.kind}
          onClick={() => actionMutation.mutate(spec.kind)}
          disabled={actionMutation.isPending || pendingJobExists} // アクション実行中や、完了待ちのジョブがあるときは、他のアクションを受け付けないようにする
        >
          {spec.kind}
        </button>
      ))}
    </>
  );
}
