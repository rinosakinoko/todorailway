import { OperationInfo } from "../../../bindings/contracts";
import { ActionRequest } from "../../../logic/useOperationInfoController/module/handleAction";
import Running from "./AfterDepature/Running";
import Stopping from "./AfterDepature/Stopping";
import TrainTypeAndName from "./AfterDepature/TrainTypeAndName";
import { ButtonSpec } from "../Display";

type RunningOrStopping = {
  dispatcherInfo: { status: "running" | "stopping" };
};
export default function AfterDepiature({
  op,
  buttonSpecGenerator,
}: {
  op: OperationInfo & RunningOrStopping;
  buttonSpecGenerator: (req: ActionRequest) => ButtonSpec;
}) {
  const trainPath = op.dispatcherInfo.trainPath;
  const dispInfo = op.dispatcherInfo;
  const availableActions = op.availableActions;

  return (
    <div>
      <header>
        {TrainTypeAndName(trainPath.trainType, trainPath.name)}
        <button {...buttonSpecGenerator({ kind: "kill", params: {} })}>
          Kill
        </button>
      </header>
      <section>
        {(() => {
          if (dispInfo.status === "running") {
            return (
              <Running
                dispInfo={dispInfo}
                availableActions={availableActions}
              />
            );
          }
          if (dispInfo.status === "stopping") {
            return (
              <Stopping
                dispInfo={dispInfo}
                availableActions={availableActions}
              />
            );
          }
        })()}
      </section>
    </div>
  );
}

export function isRunningOrStopping(
  opInfo: OperationInfo,
): opInfo is OperationInfo & RunningOrStopping {
  return (
    opInfo.dispatcherInfo.status === "running" ||
    opInfo.dispatcherInfo.status === "stopping"
  );
}
