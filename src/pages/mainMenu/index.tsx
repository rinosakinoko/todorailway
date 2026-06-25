import { OperationInfo } from "../../bindings/contracts";
import { OperationMutation } from "../../backend/useToDoRailway";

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
            kind: "initDispatchSessionNextAvailable",
          });
        }}
      ></button>
    </>
  );
}
