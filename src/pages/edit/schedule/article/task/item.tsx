import { useCallback, useMemo } from "react";
import { useScheduleEditInfo } from "../../infoStore";
import { TaskEditCommandForm } from "../../../../../bindings/contracts";
import { InlineTextEditor } from "../../../components";
import { t } from "i18next";
import GlassCard from "../../../../../components/GlassCard";
import GuardedButton from "../../../../../components/GuardedButton";
import { Link, Pin, Trash2, Unlink } from "lucide-react";

export default function Task({
  itemIndex,
  dragHandle,
  belongsToElementId,
}: {
  itemIndex: number;
  dragHandle: React.ReactNode;
  belongsToElementId?: string;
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

  const deleteElementId = useCallback(() => {
    mutate({ kind: "deleteElement" });
  }, [mutate]);

  const setElementId = useCallback(() => {
    if (!belongsToElementId) return;
    mutate({ kind: "setElement", element_id: belongsToElementId });
  }, [mutate, belongsToElementId]);

  const toggleElementId = useCallback(() => {
    if (view?.elementId) {
      deleteElementId();
    } else {
      setElementId();
    }
  }, [view, deleteElementId, setElementId, belongsToElementId]);

  if (!view) {
    return <></>;
  }

  return (
    <section>
      <GlassCard className="p-3" radius={15}>
        <header className="flex flex-row items-center justify-between gap-2">
          <div className="flex flex-row items-center justify-start gap-3">
            {dragHandle}
            <button
              className="flex h-8 w-8 flex-row items-center justify-center rounded-md bg-white/40"
              onClick={toggleElementId}
            >
              {view.elementId ? (
                belongsToElementId === view.elementId ? (
                  <Pin size={15} className="text-green-400" />
                ) : (
                  <Link size={15} className="text-cyan-500" />
                )
              ) : (
                <Unlink size={15} className="text-gray-500" />
              )}
            </button>
            <InlineTextEditor
              defaultValue={view.title || undefined}
              onConfirm={(title) => {
                mutate({ kind: "setTitle", title });
              }}
              placeholder={t("edit.schedule.task.titlePlaceholder")}
            />
          </div>
          <GuardedButton
            className="flex h-8 w-8 flex-row items-center justify-center gap-1 rounded-md p-1 text-red-600 transition-transform hover:scale-105 active:scale-95"
            onClick={deleteTask}
            confirmMessage={t("edit.schedule.task.deleteConfirm", {
              taskTitle: view.title || t("edit.schedule.task.titlePlaceholder"),
            })}
            confirmButtonLabel={t("edit.schedule.task.deleteConfirmButton")}
            cancelButtonLabel={t("edit.schedule.task.deleteCancelButton")}
          >
            <Trash2 size={20} />
          </GuardedButton>
        </header>
      </GlassCard>
    </section>
  );
}
