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
import { minToSec } from "../../../utils/time";
import TrainPathOrTimeSpace from "./trainPath";
import Task from "./task";

import { SortableList } from "../utils";
import { useMutation } from "@tanstack/react-query";
import { InlineDateTimeEditor, InlineTextEditor } from "../utils";

export default function Schedule({
  view: { view, warnings },
  mutation,
}: {
  view: ScheduleEditView;
  mutation: EditMutation;
}) {
  const mutateSchedule: Mutator<ScheduleEditCommandForm> = async (
    command: ScheduleEditCommandForm,
    option?: MutationCustomizeOptions,
  ) => {
    // 学習メモ：mutateAsyncを使うことで、mutateの完了を待つことができるようになります。
    await mutation.mutateAsync({ kind: "schedule", detail: command }, option);
  };

  return (
    <>
      <section>
        <header>
          <div>
            <h1>
              編集中：
              <InlineTextEditor
                onConfirm={(text) => {
                  mutateSchedule({ kind: "setName", name: text });
                }}
                defaultValue={view.name || undefined}
                placeholder={t("edit.schedule.namePlaceholder")}
              />
            </h1>
            {warningsIncludes(warnings, "notNamed") && (
              <p>{t("edit.schedule.warning.notNamed")}</p>
            )}
          </div>
          <div>
            {warningsIncludes(warnings, "withoutStartTime") && (
              <p>{t("edit.schedule.warning.withoutStartTime")}</p>
            )}
            <InlineDateTimeEditor
              defaultISODateTime={view.startTime}
              onConfirm={(newISODateTime) => {
                mutateSchedule({
                  kind: "setStartTime",
                  start_time: newISODateTime,
                });
              }}
            />
          </div>
          <div>
            <InlineTextEditor
              onConfirm={(text) => {
                mutateSchedule({ kind: "setNote", note: text });
              }}
              defaultValue={view.note || undefined}
              placeholder={t("edit.schedule.notePlaceholder")}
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
        </header>
        <article>
          <SortableList
            items={view.trainPaths}
            getFoldableId={(i) => {
              if (i.kind === "trainPath")
                return `trainPath-${i.view.trainPathId}`;
              return undefined;
            }}
            sortFn={async ({ from, to }) => {
              await mutateSchedule({
                kind: "reorderTrainPath",
                from_index: from,
                to_index: to,
              });
            }}
            buttons={{
              insertButton(index) {
                return (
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
                );
              },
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
            {({ item, index, dragHandle: dragHandle, openFoldState }) => {
              let mutateTrainPath: Mutator<TrainPathEditCommandForm> = async (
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
              return (
                <>
                  <button
                    onClick={() => {
                      mutateSchedule({ kind: "removeFromTrainPaths", index });
                    }}
                  >
                    {t("edit.schedule.delete")}
                  </button>
                  <TrainPathOrTimeSpace
                    view={item}
                    mutateTrainPath={mutateTrainPath}
                    warnings={extractTrainPathsWarnings(index, warnings)}
                    dragHandle={dragHandle}
                    openFoldState={openFoldState}
                  />
                </>
              );
            }}
          </SortableList>
        </article>
        <div>
          <SortableList
            items={view.tasks}
            getFoldableId={(i) => `task-${i.id}`}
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
              insertButton(index) {
                return (
                  <>
                    <button
                      onClick={() => {
                        mutateSchedule({ kind: "insertTask", index });
                      }}
                    >
                      {t("edit.schedule.newTask")}
                    </button>
                  </>
                );
              },
            }}
          >
            {({ item, index, dragHandle: dragHandle, openFoldState }) => {
              const mutateTask: Mutator<TaskEditCommandForm> = async (
                command: TaskEditCommandForm,
              ) => {
                await mutateSchedule({ kind: "editTask", index, command });
              };
              return (
                <>
                  <Task
                    key={item.id}
                    view={item}
                    mutateTask={mutateTask}
                    warnings={extractTasksWarnings(index, warnings)}
                    dragHandle={dragHandle}
                    openFoldState={openFoldState}
                  />
                  <button
                    onClick={() => {
                      mutateSchedule({ kind: "removeTask", index });
                    }}
                  >
                    {t("edit.schedule.delete")}
                  </button>
                </>
              );
            }}
          </SortableList>
        </div>
      </section>
      <section>
        {warnings.map((warning, index) => (
          <p key={index}>{JSON.stringify(warning)}</p>
        ))}
      </section>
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
export type Mutator<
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
