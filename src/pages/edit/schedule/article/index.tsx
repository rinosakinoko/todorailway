import { t } from "i18next";
import { Mutator, warningsIncludes } from "..";
import { ScheduleEditView } from "../..";
import {
  DraftScheduleWarning,
  DraftTrainPathOrSpaceTimeView,
  DraftTrainPathWarning,
  ScheduleEditCommandForm,
  TrainPathEditCommandForm,
} from "../../../../bindings/contracts";
import { minToSec } from "../../../../utils/time";
import {
  InlineDateTimeEditor,
  InlineTextEditor,
  SortableItem,
  SortableList,
} from "../../components";

import TrainPathOrTimeSpace from "./trainPath";

import React, { useMemo } from "react";
import { useFoldables } from "../../utils";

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
      <TrainPathOrSpaceTimeList
        mutateSchedule={mutateSchedule}
        views={view.trainPaths}
        warnings={warnings}
      />

      {/* <SortableList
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
      </SortableList> */}
    </article>
  );
}
function TrainPathOrSpaceTimeList({
  views,
  mutateSchedule,
  warnings,
}: {
  views: DraftTrainPathOrSpaceTimeView[];
  mutateSchedule: Mutator<ScheduleEditCommandForm>;
  warnings: DraftScheduleWarning[];
}) {
  const warningMap = useMemo(() => {
    const m = new Map<number, DraftTrainPathWarning[]>();
    for (const w of warnings) {
      if (w.kind === "trainPath") {
        const arr = m.get(w.index) ?? [];
        arr.push(...w.details);
        m.set(w.index, arr);
      }
    }
    return m;
  }, [warnings]);

  const { isOpen, toggleFoldState } = useFoldables(views, (i) => {
    i.kind === "trainPath" ? i.view.trainPathId : undefined;
  });

  type SortFn = Parameters<typeof SortableList>[0]["sortFn"];
  const sortFn: SortFn = async ({ from, to }, options) => {
    await mutateSchedule(
      {
        kind: "reorderTrainPath",
        from_index: from,
        to_index: to,
      },
      options,
    );
  };
  return (
    <>
      <SortableList
        items={views}
        sortFn={sortFn}
        draggingOverlayChildren={(item) => {
          <p>{item.kind}</p>;
        }}
      >
        {({ draggableItems, isAnyoneDragging }) => {
          return (
            <div>
              {draggableItems.map(({ item, sortId }, index) => {
                const mutateTrainPath: Mutator<
                  TrainPathEditCommandForm
                > = async (command: TrainPathEditCommandForm) => {
                  await mutateSchedule({
                    kind: "editTrainPath",
                    index,
                    command,
                  });
                };
                return (
                  <React.Fragment key={sortId}>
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
                    <SortableItem id={sortId} key={sortId}>
                      {(dragHandle) => (
                        <TrainPathOrTimeSpace
                          key={sortId}
                          view={item}
                          mutateTrainPath={mutateTrainPath}
                          warnings={warningMap.get(index) || []}
                          dragHandle={dragHandle}
                          openFoldState={{
                            isOpen: isAnyoneDragging ? false : isOpen(item),
                            toggleFoldState: () => toggleFoldState(item),
                          }}
                        />
                      )}
                    </SortableItem>
                  </React.Fragment>
                );
              })}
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
            </div>
          );
        }}
      </SortableList>
    </>
  );
}
