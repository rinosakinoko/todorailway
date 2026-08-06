import { t } from "i18next";
import { ScheduleEditView } from "..";
import { EditMutation } from "../../../backend/useToDoRailway";
import {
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

import {
  closestCenter,
  DndContext,
  DragEndEvent,
  PointerSensor,
  useSensor,
  useSensors,
} from "@dnd-kit/core";
import React from "react";
import { CSS } from "@dnd-kit/utilities";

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
  const idMapRef = React.useRef(
    new WeakMap<DraftTrainPathOrSpaceTimeView, string>(),
  );

  // IDが重複しないよう、0, 1, 2... とカウントアップ
  // useRefなので、再レンダリングされても値は保持され、衝突の危険性がない
  const sequenceRef = React.useRef(0);

  // 「すでにあるIDを返す」か「新しいIDを発行して記憶する」かを判定する
  const getIdForView = (view: DraftTrainPathOrSpaceTimeView) => {
    const map = idMapRef.current;
    let id = map.get(view);
    if (!id) {
      id = `view-${sequenceRef.current++}`;
      map.set(view, id);
    }
    return id;
  };

  // views（元のデータ配列）が更新されたときだけ、新しい items 配列を作る
  const items = React.useMemo(
    () => views.map((v) => ({ id: getIdForView(v), view: v })),
    [views],
  );

  const handleDragEnd = ({ active, over }: DragEndEvent) => {
    if (!over || active.id === over.id) return; // 移動がない、または外側にドロップしたら終了
    const from = items.findIndex((item) => item.id === active.id);
    const to = items.findIndex((item) => item.id === over.id);
    if (from < 0 || to < 0) return;
    if (active.id !== over?.id) {
      mutate({
        kind: "reorderTrainPath",
        from_index: from,
        to_index: to,
      });
    }
  };
  const sensors = useSensors(
    useSensor(PointerSensor, {
      activationConstraint: {
        distance: 5, // 5px 以上マウスを動かしたらドラッグを開始する（クリックと誤爆を防ぐ）（この設定がないと、テキストボックスへの入力ができなくなる）
      },
    }),
  );

  return (
    <>
      <DndContext
        collisionDetection={closestCenter}
        onDragEnd={handleDragEnd}
        sensors={sensors}
      >
        <SortableContext
          items={items.map((item) => item.id)}
          strategy={verticalListSortingStrategy}
        >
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
              <SortableItem key={item.id} id={item.id}>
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
}: {
  children: React.ReactNode;
  id: string;
}) {
  const {
    attributes,
    listeners,
    setNodeRef,
    transform,
    transition,
    isDragging,
  } = useSortable({ id });
  const style = {
    transform: CSS.Transform.toString(transform),
    transition,
    opacity: isDragging ? 0.5 : 1,
    cursor: isDragging ? "grabbing" : "grab",
  };
  return (
    <div ref={setNodeRef} {...attributes} {...listeners} style={style}>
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
