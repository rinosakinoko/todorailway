import { ActionRequest } from "../../logic/useOperationInfoController/module/handleAction";
import useOperationInfoController from "../../logic/useOperationInfoController/useOperationInfoController";
import AfterDepiature, {
  isRunningOrStopping,
} from "./components/AfterDepature";

export type ButtonSpec = {
  disabled: boolean;
  onClick: () => void;
  className?: string;
};
export function RunDisplay() {
  const opInfoCtrl = useOperationInfoController();

  const buttonSpecGenerator = (req: ActionRequest): ButtonSpec => {
    const availableActions = opInfoCtrl.operationInfo?.availableActions;
    if (!availableActions) return { disabled: true, onClick: () => {} };
    const actionHandler = opInfoCtrl.runAction;
    const isBusy = opInfoCtrl.isBusy;

    return { disabled: isBusy, onClick: () => actionHandler(req) };
  };
  return (
    <div>
      {opInfoCtrl.isLoading && <p>Loading...</p>}
      {opInfoCtrl.error && <p>Error: {opInfoCtrl.error.message}</p>}

      {opInfoCtrl.pendingJobId && (
        <p>Processing... job_id={opInfoCtrl.pendingJobId}</p>
      )}
      {opInfoCtrl.error && (
        <p style={{ color: "red" }}>Failed: {opInfoCtrl.error.message}</p>
      )}

      {opInfoCtrl.operationInfo?.availableActions.map((action) => {
        if (
          action.kind === "delay" ||
          action.kind === "declineReplan" ||
          action.kind === "completeTask" ||
          action.kind === "requestReplan"
        )
          return null;
        return (
          <button
            key={action.kind}
            {...buttonSpecGenerator({ kind: action.kind, params: {} })}
          >
            {action.kind}
          </button>
        );
      })}
      {}

      {(() => {
        if (!opInfoCtrl.operationInfo) return;
        if (isRunningOrStopping(opInfoCtrl.operationInfo)) {
          return (
            <AfterDepiature
              op={opInfoCtrl.operationInfo}
              buttonSpecGenerator={buttonSpecGenerator}
            />
          );
        }
      })()}
      {opInfoCtrl.operationInfo && (
        <pre>{JSON.stringify(opInfoCtrl.operationInfo, null, 2)}</pre>
      )}
    </div>
  );
}
