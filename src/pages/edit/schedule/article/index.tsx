import { t } from "i18next";
import { warningsIncludes } from "..";

import { minToSec } from "../../../../utils/time";
import {
  InlineDateTimeEditor,
  InlineTextEditor,
  SortableItem,
  SortableList,
} from "../../components";

import TrainPathOrTimeSpace from "./trainPath";

import React from "react";
import { useFoldables } from "../../utils";
import { useScheduleEditInfo } from "../infoStore";
import Task from "./task";
import { TextInputWithAction } from "../../components/inlineEditor";

export default function ScheduleArticle() {
  const mutateSchedule = useScheduleEditInfo((_, m) => m);
  const view = useScheduleEditInfo((i) => i.view);
  const warnings = useScheduleEditInfo((i) => i.warnings);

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
      <TrainPathOrSpaceTimeList />
      <TasksList />
    </article>
  );
}
function TrainPathOrSpaceTimeList() {
  const views = useScheduleEditInfo((i) => i.view.trainPaths);
  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  const { isOpen, toggleFoldState } = useFoldables(views, (i) => {
    return i.kind === "trainPath" ? i.view.trainPathId : undefined;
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
                          itemIndex={index}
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
function TasksList() {
  const views = useScheduleEditInfo((i) => i.view.tasks);
  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  type SortFn = Parameters<typeof SortableList>[0]["sortFn"];
  const sortFn: SortFn = async ({ from, to }, options) => {
    await mutateSchedule(
      {
        kind: "reorderTask",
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
          <p>{item.title}</p>;
        }}
      >
        {({ draggableItems }) => {
          return (
            <div>
              <TextInputWithAction
                onConfirm={(title) => {
                  mutateSchedule({ kind: "insertTask", index: 0 });
                  mutateSchedule({
                    kind: "editTask",
                    index: 0,
                    command: { kind: "setTitle", title },
                  });
                }}
              />
              {draggableItems.map(({ sortId }, index) => {
                return (
                  <React.Fragment key={sortId}>
                    <SortableItem id={sortId} key={sortId}>
                      {(dragHandle) => (
                        <Task itemIndex={index} dragHandle={dragHandle} />
                      )}
                    </SortableItem>
                  </React.Fragment>
                );
              })}
            </div>
          );
        }}
      </SortableList>
    </>
  );
}
