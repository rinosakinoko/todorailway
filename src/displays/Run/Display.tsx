import useOperationInfoController from "../../logic/useOperationInfoController/useOperationInfoController";
import AvailableActionButtons from "./components/AvailableActionButtons";

export function RunDisplay() {
  const op = useOperationInfoController();
  return (
    <div>
      <h1>Run Display</h1>
      {op.isLoading && <p>Loading...</p>}
      {op.error && <p>Error: {op.error.message}</p>}
      {op.operationInfo && (
        <AvailableActionButtons
          actionHandler={op.runAction}
          availableActions={op.operationInfo.availableActions}
          isBusy={op.isBusy}
        />
      )}

      {op.pendingJobId && <p>Processing... job_id={op.pendingJobId}</p>}
      {op.error && <p style={{ color: "red" }}>Failed: {op.error.message}</p>}

      {op.operationInfo && (
        <pre>{JSON.stringify(op.operationInfo, null, 2)}</pre>
      )}
    </div>
  );
}
