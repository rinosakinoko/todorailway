import { t } from "i18next";
import { ScheduleEditView } from "..";
import { EditMutation } from "../../../backend/useToDoRailway";
import {
  arrayMove,
  SortableContext,
  useSortable,
  verticalListSortingStrategy,
} from "@dnd-kit/sortable";
import {
  DraftScheduleWarning,
  DraftTaskWarning,
  DraftTrainPathOrSpaceTimeView,
  DraftTrainPathWarning,
  ScheduleEditCommandForm,
  TaskEditCommandForm,
  TrainPathEditCommandForm,
} from "../../../bindings/contracts";
import {
  ISOLocalDateTime,
  toLocalDateTime,
  withTimeZone,
} from "../../../utils/time";
import TrainPathOrTimeSpace from "./train_path";
import Task from "./task";

import { IdentifierForFrontend } from "../../../utils/uuid";
import { closestCenter, DndContext } from "@dnd-kit/core";
import React from "react";

export default function Schedule({
  view: { view, available_commands, warnings },
  mutation,
}: {
  view: ScheduleEditView;
  mutation: EditMutation;
}) {
  const mutateSchedule: ScheduleMutation = (
    command: ScheduleEditCommandForm,
  ) => {
    mutation.mutate({ kind: "schedule", detail: command });
  };

  return (
    <>
      <div>
        <div>
          <h1>編集中：{view.name}</h1>
          {warningsIncludes(warnings, "notNamed") && (
            <p>{t("edit.schedule.warning.notNamed")}</p>
          )}
          <input
            type="text"
            onBlur={(e) => {
              mutateSchedule({ kind: "setName", name: e.currentTarget.value });
            }}
          />
        </div>
        <div>
          <p>{toLocalDateTime(view.startTime)}</p>
          {warningsIncludes(warnings, "withoutStartTime") && (
            <p>{t("edit.schedule.warning.withoutStartTime")}</p>
          )}
          <input
            type="datetime-local"
            value={toLocalDateTime(view.startTime)}
            onChange={(e) => {
              if (e.currentTarget.value) {
                mutateSchedule({
                  kind: "setStartTime",
                  start_time: withTimeZone(
                    e.currentTarget.value as ISOLocalDateTime,
                  ),
                });
              }
            }}
          />
        </div>
        <div>
          <TrainPathOrTimeSpaceSortableList
            mutate={mutateSchedule}
            views={view.trainPaths}
            warnings={warnings}
          />
        </div>
        <div>
          {view.tasks.map((task, index) => {
            const mutateTask: TaskMutation = (command: TaskEditCommandForm) => {
              mutateSchedule({ kind: "editTask", index, command });
            };
            return (
              <>
                <button
                  onClick={() => {
                    mutateSchedule({ kind: "insertTask", index });
                  }}
                >
                  {t("edit.schedule.newTask")}
                </button>
                <Task
                  key={task.id}
                  view={task}
                  mutate={mutateTask}
                  warnings={extractTasksWarnings(index, warnings)}
                />
                <button
                  onClick={() => {
                    mutateSchedule({ kind: "removeTask", index });
                  }}
                >
                  {t("edit.schedule.task.delete")}
                </button>
              </>
            );
          })}
          <button
            onClick={() => {
              mutateSchedule({ kind: "pushTask" });
            }}
          >
            {t("edit.schedule.newTask")}
          </button>
        </div>
        <button
          onClick={() => {
            mutation.mutate({ kind: "close" });
          }}
        >
          {t("edit.schedule.close")}
        </button>
        <button
          disabled={!(warnings.length === 0)}
          onClick={() => {
            mutation.mutate({ kind: "finalize" });
          }}
        >
          {t("edit.schedule.finalize")}
        </button>
      </div>
      <div>
        {warnings.map((warning, index) => (
          <p key={index}>{JSON.stringify(warning)}</p>
        ))}
      </div>
    </>
  );
}

function TrainPathOrTimeSpaceSortableList({
  views,
  mutate,
  warnings,
}: {
  views: DraftTrainPathOrSpaceTimeView[];
  mutate: ScheduleMutation;
  warnings: DraftScheduleWarning[];
}) {
  const handleDragEnd = (event: any) => {
    const { active, over } = event;
    if (active.id !== over?.id) {
      const oldIndex = views.indexOf(active.id);
      const newIndex = views.indexOf(over.id);

      mutate({
        kind: "reorderTrainPath",
        from_index: oldIndex,
        to_index: newIndex,
      });
    }
  };
  let items = views.map((view) => {
    let id =
      view.kind === "trainPath"
        ? view.view.trainPathId
        : IdentifierForFrontend();
    return { id, view };
  });

  return (
    <>
      <DndContext collisionDetection={closestCenter} onDragEnd={handleDragEnd}>
        <SortableContext items={items} strategy={verticalListSortingStrategy}>
          <div>
            {items.map((item, index) => (
              <React.Fragment key={item.id}>
                <button
                  onClick={() => {
                    mutate({ kind: "insertTrainPath", index });
                  }}
                >
                  {t("edit.schedule.newTrainPath")}
                </button>
                <hr />
                <button
                  onClick={() => {
                    mutate({ kind: "removeFromTrainPaths", index });
                  }}
                >
                  {t("edit.schedule.delete")}
                </button>
                <SortableItem
                  key={item.id}
                  id={item.id}
                  index={items.indexOf(item)}
                >
                  <TrainPathOrTimeSpace
                    view={item.view}
                    mutate={(command: TrainPathEditCommandForm) => {
                      mutate({
                        kind: "editTrainPath",
                        index,
                        command,
                      });
                    }}
                    warnings={extractTrainPathsWarnings(
                      items.indexOf(item),
                      warnings,
                    )}
                  />
                </SortableItem>
              </React.Fragment>
            ))}
          </div>
        </SortableContext>
      </DndContext>
      <button
        onClick={() => {
          mutate({ kind: "pushTrainPath" });
        }}
      >
        {t("edit.schedule.newTrainPath")}
      </button>
    </>
  );
}
function SortableItem({
  children,
  id,
  index,
}: {
  children: React.ReactNode;
  id: string;
  index: number;
}) {
  const { attributes, listeners, setNodeRef } = useSortable({ id });
  return (
    <div ref={setNodeRef} {...attributes} {...listeners}>
      {children}
    </div>
  );
}

export type TrainPathOrSpaceTimeEditView =
  ScheduleEditView["view"]["trainPaths"][number];
export type TaskEditView = ScheduleEditView["view"]["tasks"][number];
export type ScheduleMutation = (command: ScheduleEditCommandForm) => void;
export type TrainPathOrSpaceTimeMutation = (
  command: TrainPathEditCommandForm,
) => void;
export type TaskMutation = (command: TaskEditCommandForm) => void;
function extractTrainPathsWarnings(
  index: number,
  warnings: DraftScheduleWarning[],
): DraftTrainPathWarning[] {
  return warnings
    .filter((w) => w.kind === "trainPath")
    .filter((w) => w.index === index)
    .flatMap((w) => w.details);
}

function extractTasksWarnings(
  index: number,
  warnings: DraftScheduleWarning[],
): DraftTaskWarning[] {
  return warnings
    .filter((w) => w.kind === "task")
    .filter((w) => w.index === index)
    .flatMap((w) => w.details);
}

export function warningsIncludes<W extends { kind: string }>(
  warnings: W[],
  kind: W["kind"],
): boolean {
  return warnings.some((w) => w.kind === kind);
}
