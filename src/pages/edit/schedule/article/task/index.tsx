import { useCallback, useMemo } from "react";
import { useScheduleEditInfo } from "../../infoStore";
import { TaskEditCommandForm } from "../../../../../bindings/contracts";
import { InlineTextEditor } from "../../../components";
import { t } from "i18next";
import { warningsIncludes } from "../..";

export default function Task({
  itemIndex,
  dragHandle,
}: {
  itemIndex: number;
  dragHandle: React.ReactNode;
}) {
  const [mutateSchedule, view, scheduleWarnings] = useScheduleEditInfo(
    (i, m) => [m, i.view.tasks[itemIndex], i.warnings],
  );

  const warnings = useMemo(() => {
    return scheduleWarnings
      .filter((w) => w.kind === "task")
      .filter((w) => w.index === itemIndex)
      .flatMap((w) => w.details);
  }, [scheduleWarnings]);

  const mutate = useCallback(
    async (command: TaskEditCommandForm) => {
      await mutateSchedule({
        kind: "editTask",
        index: itemIndex,
        command,
      });
    },
    [mutateSchedule, itemIndex],
  );

  const deleteTask = useCallback(() => {
    mutateSchedule({ kind: "removeTask", index: itemIndex });
  }, [mutateSchedule, itemIndex]);

  if (!view) {
    return <></>;
  }
  return (
    <section className="glass p-5">
      <header>
        {dragHandle}

        <InlineTextEditor
          defaultValue={view.title || undefined}
          onConfirm={(title) => {
            mutate({ kind: "setTitle", title });
          }}
          placeholder={t("edit.schedule.task.titlePlaceholder")}
        />
      </header>
      <article>
        {warningsIncludes(warnings, "notTitled") && (
          <p>{t("edit.schedule.task.warning.notTitled")}</p>
        )}
      </article>
    </section>
  );
}
