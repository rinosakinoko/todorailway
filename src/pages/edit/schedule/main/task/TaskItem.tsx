import React, { useCallback, useMemo } from "react";
import { useScheduleEditInfo } from "../../infoStore";
import { TaskEditCommandForm } from "../../../../../bindings/contracts";
import { InlineTextEditor, WarningMessage } from "../../../components";
import { t } from "i18next";
import GuardedButton from "../../../../../components/GuardedButton";
import { Link, Pin, Trash2, Unlink } from "lucide-react";
import { useShallow } from "zustand/shallow";
import { Mutator } from "../..";
import { AnimatePresence, motion } from "motion/react";

export const Task = React.memo(
  ({
    taskId,
    dragHandle,
    belongsToElementId,
  }: {
    taskId: string;
    dragHandle: React.ReactNode;
    belongsToElementId?: string;
  }) => {
    const view = useScheduleEditInfo(
      useShallow(({ view }) => view.tasks.find((t) => t.id === taskId)),
    );
    const scheduleWarnings = useScheduleEditInfo(useShallow((i) => i.warnings));
    const mutateSchedule = useScheduleEditInfo((_, m) => m);

    const warnings = useMemo(() => {
      return scheduleWarnings
        .filter((w) => w.kind === "task")
        .filter((w) => w.id === taskId)
        .flatMap((w) => w.details);
    }, [scheduleWarnings, view]);

    const mutate = useCallback(
      async (command: TaskEditCommandForm) => {
        await mutateSchedule({
          kind: "editTask",
          id: taskId,
          command,
        });
      },
      [mutateSchedule, view],
    );

    const deleteTask = useCallback(() => {
      mutateSchedule({ kind: "removeTask", id: taskId });
    }, [mutateSchedule, taskId]);

    if (!view) {
      return <></>;
    }

    return (
      <AnimatePresence>
        <motion.article
          initial={{ opacity: 0, scale: 0.9 }}
          animate={{ opacity: 1, scale: 1 }}
          exit={{ opacity: 0, scale: 0.9 }}
        >
          <section className="rounded-lg bg-gray-700 p-3">
            <div className="flex flex-row items-center justify-between gap-2">
              <div className="flex flex-row items-center justify-start gap-3">
                {dragHandle}
                <ElementIdButton
                  ownerElemId={belongsToElementId}
                  taskId={taskId}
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
                  taskTitle:
                    view.title || t("edit.schedule.task.titlePlaceholder"),
                })}
                confirmButtonLabel={t("edit.schedule.task.deleteConfirmButton")}
                cancelButtonLabel={t("edit.schedule.task.deleteCancelButton")}
                confirmButtonColor="red"
              >
                <Trash2 size={20} />
              </GuardedButton>
            </div>

            <WarningMessage
              message={t("edit.schedule.warning.taskHasInvalidElementId")}
              isVisible={warnings.some((w) => w.kind === "hasInvalidElementId")}
            />
          </section>
        </motion.article>
      </AnimatePresence>
    );
  },
);

function ElementIdButton({
  ownerElemId,
  taskId,
  mutate,
}: {
  ownerElemId?: string;
  taskId: string;
  mutate: Mutator<TaskEditCommandForm>;
}) {
  const view = useScheduleEditInfo(
    useShallow((i) => i.view.tasks.find((t) => t.id === taskId)),
  );
  const warnings = useScheduleEditInfo(useShallow((i) => i.warnings));

  const hasInvalidElemId = useMemo(() => {
    return (
      warnings
        .filter((w) => w.kind === "task")
        .filter((w) => w.id === taskId)
        .flatMap((w) => w.details)
        .filter((w) => w.kind === "hasInvalidElementId").length > 0
    );
  }, [taskId, warnings]);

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

  const buttonCommonStyle =
    "flex h-8 w-8 flex-row items-center justify-center rounded-md bg-gray-600 hover:scale-110 active:scale-95";
  if (isOrphanTask) {
    return (
      <button
        className={`flex h-8 w-8 flex-row items-center justify-center rounded-md ${ownerNotSpecified ? "" : "bg-gray-600 hover:scale-110 active:scale-95"}`}
        onClick={setElementId}
        disabled={ownerNotSpecified}
      >
        {<Unlink size={15} className="text-gray-300" />}
      </button>
    );
  }
  if (isOwnedBySpecificElem) {
    return (
      <button className={buttonCommonStyle} onClick={deleteElementId}>
        {<Pin size={15} className="text-green-400" />}
      </button>
    );
  }
  if (hasInvalidElemId) {
    return (
      <button className={buttonCommonStyle} onClick={deleteElementId}>
        {<Link size={15} className="text-red-500" />}
      </button>
    );
  }
  return (
    <GuardedButton
      className={buttonCommonStyle}
      onClick={ownerNotSpecified ? deleteElementId : setElementId}
      confirmButtonColor="sky"
      confirmMessage={t("edit.schedule.task.linkChangeConfirm")}
      confirmButtonLabel={t("edit.schedule.task.linkChangeConfirmButton")}
      cancelButtonLabel={t("edit.schedule.task.linkChangeCancelButton")}
    >
      {<Link size={15} className={`${"text-sky-500"}`} />}
    </GuardedButton>
  );
}
