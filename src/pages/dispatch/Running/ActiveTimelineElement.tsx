import { DispatchMutation } from "../../../backend/useToDoRailway";
import { ActivatedTimelineElementView } from "../../../bindings/contracts";
import { nowISOString } from "../../../utils/time";

export function ActiveTimelineElement({
  view,
  mutation,
}: {
  view: ActivatedTimelineElementView;
  mutation: DispatchMutation;
}) {
  return (
    <div className="flex flex-col gap-2 rounded-md bg-gray-700 p-2">
      <p className="font-bold">{view.name}</p>
      <p className="text-sm text-gray-400">{view.description}</p>
      <button
        onClick={() => mutation.mutate({ kind: "next", now: nowISOString() })}
      >
        Next
      </button>
    </div>
  );
}
