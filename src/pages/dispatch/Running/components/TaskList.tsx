import { Check } from "lucide-react";
import { RunningView } from "../..";
import { DispatchMutation } from "../../../../backend/useToDoRailway";
import { nowISOString } from "../../../../utils/time";
import { t } from "i18next";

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
    <div className="flex h-full w-[90%] flex-col items-center justify-start gap-3 p-1">
      <p className="text-center text-lg text-white/50">
        {tasks.filter((t) => t.elementId === elemId).length === 0 ? (
          <span>{t("dispatch.noTasksForThisTimelineElement")}</span>
        ) : (
          <span className="md:hidden">{t("scrollable")}</span>
        )}
      </p>
      {tasks
        .filter((t) => t.elementId === elemId)
        .map((t) => (
          <TaskListItem key={t.id} task={t} mutation={mutation} />
        ))}
      <hr />
      {tasks
        .filter((t) => t.elementId === null)
        .map((t) => (
          <TaskListItem key={t.id} task={t} mutation={mutation} />
        ))}
    </div>
  );
}

function TaskListItem({
  task: t,
  mutation,
}: {
  task: RunningView["tasks"][number];
  mutation: DispatchMutation;
}) {
  return (
    <button
      key={t.id}
      onClick={() =>
        mutation.mutate({
          kind: "completeTask",
          task_id: t.id,
          now: nowISOString(),
        })
      }
      className={`line-clamp-1 flex w-full max-w-full flex-row items-center justify-start gap-3 overflow-hidden rounded-lg px-3 py-2 text-lg text-ellipsis whitespace-nowrap transition-transform ${t.status.status === "completed" ? "text-white/50" : "hover:scale-105 active:scale-95"} ${t.elementId === null ? "" : "bg-gray-500/20"}`}
    >
      <span
        className={`${t.status.status === "completed" ? "bg-lime-500/50" : "bg-gray-500/50"} h-6 w-6 rounded-sm border-2 border-gray-500`}
      >
        {t.status.status === "completed" && (
          <Check className="mx-auto my-auto h-4 w-4 text-lime-500" />
        )}
      </span>
      {t.title}
    </button>
  );
}
