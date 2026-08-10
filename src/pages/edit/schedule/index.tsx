import { t } from "i18next";
import { ScheduleEditView } from "..";
import { EditMutation } from "../../../backend/useToDoRailway";

import {
  DraftScheduleWarning,
  DraftTaskWarning,
  DraftTrainPathWarning,
  EditCommandForm,
  OperationInfo,
  ScheduleEditCommandForm,
  TaskEditCommandForm,
  TimelineElementEditCommandForm,
  TrainPathEditCommandForm,
} from "../../../bindings/contracts";
import {
  ISOLocalDateTime,
  minToSec,
  toLocalDateTime,
  withTimeZone,
} from "../../../utils/time";
import TrainPathOrTimeSpace from "./train_path";
import Task from "./task";

import { SortableList } from "../utils";
import { useMutation } from "@tanstack/react-query";

export default function Schedule({
  view: { view, warnings },
  mutation,
}: {
  view: ScheduleEditView;
  mutation: EditMutation;
}) {
  const mutateSchedule: Mutatior<ScheduleEditCommandForm> = async (
    command: ScheduleEditCommandForm,
    option?: MutationCustomizeOptions,
  ) => {
    // 学習メモ：mutateAsyncを使うことで、mutateの完了を待つことができるようになります。
    await mutation.mutateAsync({ kind: "schedule", detail: command }, option);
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
        </div>
        <div>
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
          <SortableList
            items={view.trainPaths}
            sortFn={async ({ from, to }) => {
              await mutateSchedule({
                kind: "reorderTrainPath",
                from_index: from,
                to_index: to,
              });
            }}
            buttons={{
              pushNewItemButton() {
                return (
                  <>
                    <button
                      onClick={() => {
                        mutateSchedule({ kind: "pushTrainPath" });
                      }}
                    >
                      {t("edit.schedule.newTrainPath")}
                    </button>
                    <button
                      onClick={() => {
                        mutateSchedule({
                          kind: "pushSpaceTime",
                          duration_sec: minToSec(5),
                        });
                      }}
                    >
                      {t("edit.schedule.newSpaceTime")}
                    </button>
                  </>
                );
              },
            }}
          >
            {({ item, index }) => {
              let mutateTrainPath: Mutatior<TrainPathEditCommandForm> = async (
                command: TrainPathEditCommandForm,
                option?: MutationCustomizeOptions,
              ) => {
                await mutateSchedule(
                  {
                    kind: "editTrainPath",
                    index,
                    command,
                  },
                  option,
                );
              };
              return {
                insertButton: (
                  <>
                    <button
                      onClick={() => {
                        mutateSchedule({ kind: "insertTrainPath", index });
                      }}
                    >
                      {t("edit.schedule.newTrainPath")}
                    </button>
                    <button
                      onClick={() => {
                        mutateSchedule({
                          kind: "insertSpaceTime",
                          duration_sec: minToSec(5),
                          index,
                        });
                      }}
                    >
                      {t("edit.schedule.newSpaceTime")}
                    </button>
                  </>
                ),
                header: (
                  <>
                    <p>{item.kind}</p>
                  </>
                ),
                sortableItem: (
                  <>
                    <TrainPathOrTimeSpace
                      view={item}
                      mutateTrainPath={mutateTrainPath}
                      warnings={extractTrainPathsWarnings(index, warnings)}
                    />
                    <button
                      onClick={() => {
                        mutateSchedule({ kind: "removeFromTrainPaths", index });
                      }}
                    >
                      {t("edit.schedule.delete")}
                    </button>
                  </>
                ),
              };
            }}
          </SortableList>
        </div>
        <div>
          <SortableList
            items={view.tasks}
            sortFn={async ({ from, to }) => {
              await mutateSchedule({
                kind: "reorderTask",
                from_index: from,
                to_index: to,
              });
            }}
            buttons={{
              pushNewItemButton() {
                return (
                  <button
                    onClick={() => {
                      mutateSchedule({ kind: "pushTask" });
                    }}
                  >
                    {t("edit.schedule.newTask")}
                  </button>
                );
              },
            }}
          >
            {({ item, index }) => {
              const mutateTask: Mutatior<TaskEditCommandForm> = async (
                command: TaskEditCommandForm,
              ) => {
                await mutateSchedule({ kind: "editTask", index, command });
              };
              return {
                sortableItem: (
                  <>
                    <Task
                      key={item.id}
                      view={item}
                      mutateTask={mutateTask}
                      warnings={extractTasksWarnings(index, warnings)}
                    />
                    <button
                      onClick={() => {
                        mutateSchedule({ kind: "removeTask", index });
                      }}
                    >
                      {t("edit.schedule.delete")}
                    </button>
                  </>
                ),
                header: (
                  <>
                    <p>{item.title}</p>
                  </>
                ),
                insertButton: (
                  <>
                    <button
                      onClick={() => {
                        mutateSchedule({ kind: "insertTask", index });
                      }}
                    >
                      {t("edit.schedule.newTask")}
                    </button>
                  </>
                ),
              };
            }}
          </SortableList>
        </div>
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
export type MutationCustomizeOptions = Parameters<
  ReturnType<
    typeof useMutation<OperationInfo, unknown, EditCommandForm>
  >["mutate"]
>[1];
export type Mutatior<
  F extends
    | ScheduleEditCommandForm
    | TrainPathEditCommandForm
    | TaskEditCommandForm
    | TimelineElementEditCommandForm,
> = (command: F, option?: MutationCustomizeOptions) => Promise<void>;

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
