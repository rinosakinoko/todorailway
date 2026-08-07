import { t } from "i18next";
import { ScheduleEditView } from "..";
import { EditMutation } from "../../../backend/useToDoRailway";

import {
  DraftScheduleWarning,
  DraftTaskWarning,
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

import { SortableList } from "../utils";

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
          <p>{view.note}</p>
          <input
            type="text"
            defaultValue={view.note ? view.note : ""}
            onBlur={(e) => {
              mutateSchedule({ kind: "setNote", note: e.currentTarget.value });
            }}
          />
          <input
            type="button"
            value={t("edit.schedule.delete")}
            onClick={() => {
              mutateSchedule({ kind: "deleteNote" });
            }}
          />
        </div>
        <div>
          <SortableList
            items={view.trainPaths}
            fns={{
              sortFn: ({ from, to }) => {
                mutateSchedule({
                  kind: "reorderTrainPath",
                  from_index: from,
                  to_index: to,
                });
              },
              pushNewItemFn: () => {
                mutateSchedule({ kind: "pushTrainPath" });
              },
              insertNewItemFn: (index) => {
                mutateSchedule({ kind: "insertTrainPath", index });
              },
              deleteItemFn: (index) => {
                mutateSchedule({ kind: "removeFromTrainPaths", index });
              },
            }}
            labels={{
              NewItemFnLabel: t("edit.schedule.newTrainPath"),
              deleteItemFnLabel: t("edit.schedule.delete"),
            }}
            childComponent={({ item, index }) => (
              <TrainPathOrTimeSpace
                view={item}
                mutate={(command: TrainPathEditCommandForm) => {
                  mutateSchedule({
                    kind: "editTrainPath",
                    index,
                    command,
                  });
                }}
                warnings={extractTrainPathsWarnings(index, warnings)}
              />
            )}
          />
        </div>
        <div>
          <SortableList
            items={view.tasks}
            fns={{
              sortFn: ({ from, to }) => {
                mutateSchedule({
                  kind: "reorderTask",
                  from_index: from,
                  to_index: to,
                });
              },
              pushNewItemFn: () => {
                mutateSchedule({ kind: "pushTask" });
              },
              insertNewItemFn: (index) => {
                mutateSchedule({ kind: "insertTask", index });
              },
              deleteItemFn: (index) => {
                mutateSchedule({ kind: "removeTask", index });
              },
            }}
            labels={{
              NewItemFnLabel: t("edit.schedule.newTask"),
              deleteItemFnLabel: t("edit.schedule.task.delete"),
            }}
            childComponent={({ item, index }) => {
              const mutateTask: TaskMutation = (
                command: TaskEditCommandForm,
              ) => {
                mutateSchedule({ kind: "editTask", index, command });
              };
              return (
                <Task
                  key={item.id}
                  view={item}
                  mutate={mutateTask}
                  warnings={extractTasksWarnings(index, warnings)}
                />
              );
            }}
          />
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
