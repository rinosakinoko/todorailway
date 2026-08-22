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

import React, { useMemo } from "react";
import { useFoldables } from "../../utils";
import { useScheduleEditInfo } from "../infoStore";
import Task from "./task";
import { TextInputWithAction } from "../../components/inlineEditor";
import { DummyDragHandle, useLocalizedSort } from "../../components/sortable";
import { useShallow } from "zustand/shallow";
import GlassCard from "../../../../components/GlassCard";
import { BetweenHorizonalStart, ClockPlus, Plus } from "lucide-react";
import WithTip from "../../../../components/WithTip";

export default function ScheduleArticle() {
  const mutateSchedule = useScheduleEditInfo((_, m) => m);
  const view = useScheduleEditInfo((i) => i.view);
  const warnings = useScheduleEditInfo((i) => i.warnings);

  return (
    <article className="flex flex-col gap-4">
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
  const trainPathIds = useScheduleEditInfo(
    useShallow((i) =>
      i.view.trainPaths.map((v) =>
        v.kind === "trainPath" ? v.view.trainPathId : v.duration_sec,
      ),
    ),
  );
  const trainPathList = useMemo(
    () =>
      trainPathIds.map((idOrDuration) => {
        if (typeof idOrDuration === "number") {
          return { kind: "spaceTime", duration_sec: idOrDuration };
        }
        return { kind: "trainPath", id: idOrDuration };
      }),
    [trainPathIds],
  );
  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  const { isOpen, toggleFoldState } = useFoldables(trainPathList, (i) => {
    return i.kind === "trainPath" ? i.id : undefined;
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
  const {
    sortController,
    draggingItemSortId,
    isAnyoneDragging,
    sortableLocalItems: itemsWithSortId,
  } = useLocalizedSort(trainPathList);
  return (
    <>
      <SortableList
        itemsWithSortId={itemsWithSortId}
        sortFn={sortFn}
        draggingOverlayChildren={
          <TrainPathOrTimeSpace
            dragHandle={<DummyDragHandle />}
            itemIndex={itemsWithSortId.findIndex(
              (i) => i.sortId === draggingItemSortId,
            )}
            openFoldState={{ isOpen: false, toggleFoldState: () => {} }}
          />
        }
        sortController={sortController}
      >
        <GlassCard className="flex flex-col gap-2 p-5" radius={20}>
          {itemsWithSortId.map(({ item, sortId, originalIndex }) => {
            return (
              <div className="flex flex-col gap-2" key={sortId}>
                <NewTrainPathButton
                  index={originalIndex}
                  className={isAnyoneDragging ? "opacity-20" : ""}
                />
                <SortableItem id={sortId} key={sortId}>
                  {(dragHandle) => (
                    <TrainPathOrTimeSpace
                      itemIndex={originalIndex}
                      dragHandle={dragHandle}
                      openFoldState={{
                        isOpen: isAnyoneDragging ? false : isOpen(item),
                        toggleFoldState: () => toggleFoldState(item),
                      }}
                    />
                  )}
                </SortableItem>
              </div>
            );
          })}
          <NewTrainPathButton
            className={isAnyoneDragging ? "opacity-20" : ""}
          />
        </GlassCard>
      </SortableList>
    </>
  );
}
function NewTrainPathButton({
  index,
  className,
}: {
  index?: number;
  className?: string;
}) {
  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  const newTrainPath = index
    ? () => {
        mutateSchedule({
          kind: "insertTrainPath",
          index,
        });
      }
    : () => {
        mutateSchedule({
          kind: "pushTrainPath",
        });
      };
  const newSpaceTime = index
    ? () => {
        mutateSchedule({
          kind: "insertSpaceTime",
          duration_sec: minToSec(5),
          index,
        });
      }
    : () => {
        mutateSchedule({
          kind: "pushSpaceTime",
          duration_sec: minToSec(5),
        });
      };
  return (
    <div
      className={`flex flex-row justify-between gap-2 px-30 ${className || ""}`}
    >
      <WithTip description={t("edit.schedule.newTrainPath")}>
        <button onClick={newTrainPath} className="flex flex-row gap-2">
          <BetweenHorizonalStart size={20} />
        </button>
      </WithTip>
      <WithTip description={t("edit.schedule.newSpaceTime")}>
        <button onClick={newSpaceTime} className="flex flex-row gap-2">
          <ClockPlus size={20} />
        </button>
      </WithTip>
    </div>
  );
}

function TasksList() {
  const taskIds = useScheduleEditInfo(
    useShallow((i) => i.view.tasks.map((v) => v.id)),
  );
  const taskList = useMemo(
    () =>
      taskIds.map((id) => ({
        id,
      })),
    [taskIds],
  );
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
  const {
    sortController,
    draggingItemSortId,

    sortableLocalItems: itemsWithSortId,
  } = useLocalizedSort(taskList);
  return (
    <>
      <SortableList
        itemsWithSortId={itemsWithSortId}
        sortFn={sortFn}
        sortController={sortController}
        draggingOverlayChildren={
          <Task
            itemIndex={itemsWithSortId.findIndex(
              (i) => i.sortId === draggingItemSortId,
            )}
            dragHandle={<DummyDragHandle />}
          />
        }
      >
        <GlassCard className="flex flex-col gap-2.5 p-5" radius={20}>
          <div className="flex flex-row items-center justify-start gap-2.5 rounded-xl bg-white/50 p-3">
            <Plus size={20} />
            <TextInputWithAction
              onConfirm={(title) => {
                mutateSchedule({ kind: "insertTask", index: 0 });
                mutateSchedule({
                  kind: "editTask",
                  index: 0,
                  command: { kind: "setTitle", title },
                });
              }}
              placeholder={t("edit.schedule.task.typeNewTaskTitleHere")}
            />
          </div>
          {itemsWithSortId.map(({ sortId, originalIndex }) => {
            return (
              <React.Fragment key={sortId}>
                <SortableItem id={sortId} key={sortId}>
                  {(dragHandle) => (
                    <Task itemIndex={originalIndex} dragHandle={dragHandle} />
                  )}
                </SortableItem>
              </React.Fragment>
            );
          })}
        </GlassCard>
      </SortableList>
    </>
  );
}
