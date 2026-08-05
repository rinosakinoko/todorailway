import { OperationInfo } from "../../bindings/contracts";
import { OperationMutation } from "../../backend/useToDoRailway";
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
            kind: "initDispatchSessionNextAvailable",
          });
        }}
      >
        でぃすぱっち
      </button>
      <button
        onClick={() => {
          mutation.mutate({
            kind: "editNewSchedule",
            start_time: nowISOString(), // todo: 開始時刻を入力するように変更してね
          });
        }}
      >
        すけへん
      </button>
    </>
  );
}
