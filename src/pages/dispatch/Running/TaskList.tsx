import { RunningView } from "..";
import { DispatchMutation } from "../../../backend/useToDoRailway";
import { nowISOString } from "../../../utils/time";

export function TaskList({
  tasks,
  elemId,
  mutation,
}: {
  tasks: RunningView["tasks"];
  elemId: RunningView["activatedTimelineElement"]["id"];
  mutation: DispatchMutation;
}) {
  return (
    <div className="flex flex-col items-center gap-3 overflow-auto p-1">
      {tasks
        .filter((t) => t.elementId === elemId)
        .map((t) => (
          <button
            onClick={() =>
              mutation.mutate({
                kind: "completeTask",
                task_id: t.id,
                now: nowISOString(),
              })
            }
            className="min-w-[80%] rounded-lg bg-gray-500/50 p-1 text-lg"
          >
            {t.title}
          </button>
        ))}
    </div>
  );
}
