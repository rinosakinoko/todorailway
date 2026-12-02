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
    <div className="flex h-[90%] w-[90%] flex-col items-center justify-start gap-3 p-1 py-10">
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
      disabled={t.status.status === "completed"}
      onClick={() =>
        mutation.mutate({
          kind: "completeTask",
          task_id: t.id,
          now: nowISOString(),
        })
      }
      className={`line-clamp-1 flex w-full max-w-full flex-row items-center justify-start gap-3 overflow-hidden rounded-sm bg-mist-800/50 px-3 py-2 text-lg text-ellipsis whitespace-nowrap transition-transform not-disabled:hover:scale-105 not-disabled:active:scale-95 disabled:bg-green-700/50 disabled:text-white/50`}
    >
      <span
        className={`${t.status.status === "completed" ? "border-green-700/50 bg-green-700/50" : "border-mist-600 bg-mist-800"} inline-flex h-6 w-6 min-w-6 items-center justify-center rounded-sm border-2`}
      >
        {t.status.status === "completed" && (
          <Check className="text-green-600" strokeWidth={3} size={25} />
        )}
      </span>
      {t.title}
    </button>
  );
}
