import { useCallback, useMemo } from "react";
import { useScheduleEditInfo } from "../../infoStore";
import { TaskEditCommandForm } from "../../../../../bindings/contracts";
import { InlineTextEditor, WarningMessage } from "../../../components";
import { t } from "i18next";
import GlassCard from "../../../../../components/GlassCard";
import GuardedButton from "../../../../../components/GuardedButton";
import { Link, Pin, Trash2, TriangleAlert, Unlink } from "lucide-react";
import { useShallow } from "zustand/shallow";
import { Mutator } from "../..";
import { vi } from "vitest";

export default function Task({
  itemIndex,
  dragHandle,
  belongsToElementId,
}: {
  itemIndex: number;
  dragHandle: React.ReactNode;
  belongsToElementId?: string;
}) {
  const [view, scheduleWarnings] = useScheduleEditInfo(
    useShallow(({ view, warnings }) => [view.tasks[itemIndex], warnings]),
  );
  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  const warnings = useMemo(() => {
    return scheduleWarnings
      .filter((w) => w.kind === "task" || w.kind === "taskHasInvalidElementId")
      .filter((w) => w.index === itemIndex);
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
    <section>
      <GlassCard className="p-3" radius={15}>
        <header className="flex flex-row items-center justify-between gap-2">
          <div className="flex flex-row items-center justify-start gap-3">
            {dragHandle}
            <ElementIdButton
              ownerElemId={belongsToElementId}
              itemIndex={itemIndex}
              mutate={mutate}
            />
            <InlineTextEditor
              defaultValue={view.title || undefined}
              onConfirm={(title) => {
                mutate({ kind: "setTitle", title });
              }}
              placeholder={t("edit.schedule.task.titlePlaceholder")}
            />
          </div>
          <GuardedButton
            className="flex h-8 w-8 flex-row items-center justify-center gap-1 rounded-md p-1 transition-transform hover:scale-105 active:scale-95"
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
        <WarningMessage
          messages={[t("edit.schedule.task.warning.notTitled")]}
          isVisible={warnings.some(
            (w) =>
              w.kind === "task" &&
              w.details.some((d) => d.kind === "notTitled"),
          )}
        />
        <WarningMessage
          messages={[t("edit.schedule.warning.taskHasInvalidElementId")]}
          isVisible={warnings.some((w) => w.kind === "taskHasInvalidElementId")}
        />
      </GlassCard>
    </section>
  );
}

function ElementIdButton({
  ownerElemId,
  itemIndex,
  mutate,
}: {
  ownerElemId?: string;
  itemIndex: number;
  mutate: Mutator<TaskEditCommandForm>;
}) {
  const [view, warnings] = useScheduleEditInfo(
    useShallow((i) => [i.view.tasks[itemIndex], i.warnings]),
  );

  const hasInvalidElemId = useMemo(() => {
    return (
      warnings
        .filter((w) => w.kind === "taskHasInvalidElementId")
        .filter((w) => w.index === itemIndex).length > 0
    );
  }, [view, warnings]);

  const deleteElementId = useCallback(() => {
    mutate({ kind: "deleteElement" });
  }, [mutate]);

  const setElementId = useCallback(() => {
    if (!ownerElemId) return;
    mutate({ kind: "setElement", element_id: ownerElemId });
  }, [mutate, ownerElemId]);

  if (!view) return;

  const isOrphanTask = view.elementId === null;
  const ownerNotSpecified = !ownerElemId;
  const isOwnedBySpecificElem = view.elementId === ownerElemId;

  if (isOrphanTask) {
    return (
      <button
        className={`flex h-8 w-8 flex-row items-center justify-center rounded-md ${ownerNotSpecified ? "" : "bg-white/40 hover:scale-110 active:scale-95"}`}
        onClick={setElementId}
        disabled={ownerNotSpecified}
      >
        {<Unlink size={15} className="text-gray-500" />}
      </button>
    );
  }
  if (isOwnedBySpecificElem) {
    return (
      <button
        className={`"bg-white/40 active:scale-95" flex h-8 w-8 flex-row items-center justify-center rounded-md hover:scale-110`}
        onClick={deleteElementId}
      >
        {<Pin size={15} className="text-green-500" />}
      </button>
    );
  }
  return (
    <GuardedButton
      className="flex h-8 w-8 flex-row items-center justify-center rounded-md bg-white/40 hover:scale-110 active:scale-95"
      onClick={ownerNotSpecified ? deleteElementId : setElementId}
      confirmButtonStyle="bg-cyan-500 text-white transition-transform  hover:bg-cyan-600 active:scale-90"
      confirmMessage={t("edit.schedule.task.linkChangeConfirm")}
      confirmButtonLabel={t("edit.schedule.task.linkChangeConfirmButton")}
      cancelButtonLabel={t("edit.schedule.task.linkChangeCancelButton")}
    >
      {
        <Link
          size={15}
          className={`${hasInvalidElemId ? "text-red-600" : "text-cyan-500"}`}
        />
      }
    </GuardedButton>
  );
}
