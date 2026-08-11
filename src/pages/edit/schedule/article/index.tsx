import { t } from "i18next";
import { MutationCustomizeOptions, Mutator, warningsIncludes } from "..";
import { ScheduleEditView } from "../..";
import {
  DraftScheduleWarning,
  DraftTaskWarning,
  DraftTrainPathWarning,
  ScheduleEditCommandForm,
  TaskEditCommandForm,
  TrainPathEditCommandForm,
} from "../../../../bindings/contracts";
import { minToSec } from "../../../../utils/time";
import {
  InlineDateTimeEditor,
  InlineTextEditor,
  SortableList,
} from "../../utils";
import Task from "./task";
import TrainPathOrTimeSpace from "./trainPath";
import { Trash2 } from "lucide-react";

export default function ScheduleArticle({
  view,
  mutateSchedule,
  warnings,
}: {
  view: ScheduleEditView["view"];
  mutateSchedule: Mutator<ScheduleEditCommandForm>;
  warnings: ScheduleEditView["warnings"];
}) {
  return (
    <article>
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
      <SortableList
        items={view.trainPaths}
        getFoldableId={(i) => {
          if (i.kind === "trainPath") return `trainPath-${i.view.trainPathId}`;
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
                <Trash2 />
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
                <Trash2 />
              </button>
            </>
          );
        }}
      </SortableList>
    </article>
  );
}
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
