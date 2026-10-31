import { useCallback } from "react";

import { TaskEditCommandForm } from "../../../../bindings/contracts";
import { Mutator } from "..";
import { useScheduleEditInfo } from "../infoStore";

export function useTask(taskId: string) {
  const filteredTasks = useScheduleEditInfo((s) => s.view.tasks);
  const scheduleMutate = useScheduleEditInfo((_, m) => m);
  const scheduleWarnings = useScheduleEditInfo((s) => s.warnings);

  const view = filteredTasks.find((t) => t.id === taskId);

  const warnings = scheduleWarnings
    .filter(
      (w): w is Extract<typeof w, { kind: "task" }> =>
        w.kind === "task" && w.id == taskId,
    )
    .flatMap((w) => w.details);

  const hasWarning = useCallback(
    (kind: (typeof warnings)[number]["kind"]) => {
      return warnings.some((w) => w.kind === kind);
    },
    [warnings],
  );

  const mutateTask: Mutator<TaskEditCommandForm> = useCallback(
    async (command: TaskEditCommandForm) => {
      await scheduleMutate({ kind: "editTask", id: taskId, command });
    },
    [scheduleMutate, taskId],
  );

  const deleteTask = useCallback(async () => {
    await scheduleMutate({ kind: "removeTask", id: taskId });
  }, [scheduleMutate, taskId]);

  return { view, warnings, hasWarning, mutateTask, deleteTask };
}
