import {
  ActionCommandSpec,
  DispatcherInfo,
} from "../../../../bindings/contracts";

export default function Stopping({
  dispInfo,
  availableActions,
}: {
  dispInfo: DispatcherInfo & { status: "stopping" };
  availableActions: ActionCommandSpec[];
}) {
  return <p>Stopping...</p>;
}
