import { OperationInfo } from "../../bindings/contracts";
import { OperationMutation } from "../../logic/useToDoRailway";
import { nowISOString } from "../../utils/nowISOString";

export default function MainMenu({
  info,
  mutation,
}: {
  info: OperationInfo;
  mutation: OperationMutation;
}) {
  return (
    <>
      {info.sessionInfo.status}
      {mutation.isPaused}
      <button
        onClick={() => {
          mutation.mutate({
            kind: "initDispatchSessionLatest",
            now: nowISOString(),
          });
        }}
      ></button>
    </>
  );
}
