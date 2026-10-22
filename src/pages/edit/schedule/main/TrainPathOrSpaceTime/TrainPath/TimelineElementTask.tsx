import { SortableItem, SortableList } from "../../../../components";
import {
  InlineTextEditor,
  TextInputWithAction,
} from "../../../../components/inlineEditor";
import { Link, OctagonX, Plus, Trash2, Unlink } from "lucide-react";
import { useScheduleEditInfo } from "../../../infoStore";
import { DraftTimelineElementView } from "../../../../../../bindings/contracts";
import { useCallback, useState } from "react";

export function TimelineElementTasks({
  element,
}: {
  element: DraftTimelineElementView;
}) {
  const mutate = useScheduleEditInfo((_, m) => m);
  const [isFiltering, setIsFiltering] = useState(true);

  return (
    <div className="flex h-full max-h-full flex-col gap-2">
      <div className="flex flex-row items-center gap-2 rounded-md bg-black p-2">
        <Plus />
        <TextInputWithAction
          placeholder="タスク名を入力して新規追加"
          onConfirm={(title) =>
            mutate({ kind: "pushTask", title, element_id: element.id })
          }
        />
      </div>
      <div className="flex h-full max-h-full flex-col gap-2 overflow-auto rounded-md bg-black p-2">
        <div className="">
          <button
            type="button"
            onClick={() => setIsFiltering(!isFiltering)}
            className="flex flex-row items-center gap-2"
          >
            <span className="text-mist-400">関連のみ</span>
            <span
              className={`relative inline-block h-5 w-10 rounded-full transition-colors ${isFiltering ? "bg-sky-500" : "bg-mist-500"}`}
            >
              <span
                className={`absolute top-0 left-0 inline-block h-5 w-5 rounded-full bg-white transition-transform duration-200 ${
                  // 移動量は、(親の幅) - (子の幅) = 10 - 5 = 5
                  isFiltering ? "translate-x-5" : "translate-x-0"
                }`}
              />
            </span>
          </button>
        </div>

        <TasksList element={element} isFiltering={isFiltering} />
      </div>
    </div>
  );
}

function TasksList({
  element,
  isFiltering,
}: {
  element: DraftTimelineElementView;
  isFiltering: boolean;
}) {
  const {
    isEmpty,
    deriveIconClickAction,
    deriveRelationIcon,
    deriveRelationIconColor,
    hasInvalidRelation,
    allTasks,
    relativeFilter,
    mutate,
  } = useTaskList({ element, isFiltering });

  if (isEmpty) {
    return (
      <div className="flex flex-col items-center justify-center gap-2 rounded-md p-4">
        <p className="text-mist-500">
          {isFiltering ? "関連するタスクはありません" : "タスクはありません"}
        </p>
      </div>
    );
  }
  return (
    <SortableList
      key={`${isFiltering}`}
      sortFn={({ from, to }) =>
        mutate({
          kind: "reorderTask",
          from_index: from,
          to_index: to,
        })
      }
    >
      {allTasks.map((t, idx) => (
        <div
          className={`${isFiltering && !relativeFilter[idx] ? "hidden" : ""}`}
          key={`${t.id}-${t.elementId}`}
        >
          <SortableItem id={t.id} key={`${t.id}-${t.elementId}`} index={idx}>
            {(handle) => (
              <div className="py-1">
                <article className="flex w-full flex-row items-center justify-between gap-2 rounded-md bg-mist-800 p-2">
                  <div className="flex w-full flex-row items-center gap-2">
                    <div>{handle}</div>
                    <div>
                      {isFiltering || (
                        <button
                          type="button"
                          onClick={deriveIconClickAction(t)}
                          className={`rounded-md p-2 ${deriveRelationIconColor(t)}`}
                        >
                          {deriveRelationIcon(t)}
                        </button>
                      )}
                    </div>
                    <div className="flex w-full flex-col gap-1">
                      <div className="flex w-full flex-row items-center gap-2">
                        <h5 className="w-full">
                          <InlineTextEditor
                            id={t.id}
                            value={t.title}
                            onConfirm={(title) =>
                              mutate({
                                kind: "editTask",
                                id: t.id,
                                command: { kind: "setTitle", title },
                              })
                            }
                            className="w-full rounded-md border-none p-2 outline-none focus:bg-mist-700"
                          />
                        </h5>
                      </div>
                      {hasInvalidRelation(t) && (
                        <p className="pl-2 text-sm font-bold text-red-700">
                          削除または所属先を変更してください
                        </p>
                      )}
                    </div>
                  </div>
                  <button
                    type="button"
                    onClick={() => {
                      mutate({
                        kind: "removeTask",
                        id: t.id,
                      });
                    }}
                    className="rounded-md bg-red-700/50 p-2 text-red-600 transition-colors hover:bg-red-700/80 active:bg-red-700/90"
                  >
                    <Trash2 size={16} />
                  </button>
                </article>
              </div>
            )}
          </SortableItem>
        </div>
      ))}
    </SortableList>
  );
}

function useTaskList({
  element,
  isFiltering,
}: {
  element: DraftTimelineElementView;
  isFiltering: boolean;
}) {
  const allTasks = useScheduleEditInfo((s) => s.view.tasks);
  const mutate = useScheduleEditInfo((_, m) => m);
  const warnings = useScheduleEditInfo((s) => s.warnings);
  const taskWarnings = warnings.filter((w) => w.kind === "task");
  const relativeFilter = allTasks.map((t) => t.elementId === element.id);

  // タスクの所属状態を判定する関数等 .--->>>
  const isRelated = useCallback(
    (task: (typeof allTasks)[number]) => task.elementId === element.id,
    [element.id],
  );
  const isOrphan = useCallback(
    (task: (typeof allTasks)[number]) => !task.elementId,
    [],
  );
  const hasInvalidRelation = useCallback(
    (task: (typeof allTasks)[number]) =>
      taskWarnings
        .filter((w) => w.id === task.id)
        .filter((w) =>
          w.details.map((d) => d.kind).includes("hasInvalidElementId"),
        ).length > 0,
    [taskWarnings],
  );
  const deriveRelationIcon = useCallback(
    (task: (typeof allTasks)[number]) => {
      if (isOrphan(task)) {
        return <Unlink size={16} />;
      }
      if (hasInvalidRelation(task)) {
        return <OctagonX size={16} strokeWidth={3} />;
      }

      return <Link size={16} />;
    },
    [isOrphan, hasInvalidRelation],
  );
  const deriveRelationIconColor = useCallback(
    (task: (typeof allTasks)[number]) => {
      const defaultBgStyle =
        "bg-white/10 transition-colors hover:bg-white/20 active:bg-white/30";
      if (isRelated(task)) {
        return `text-sky-500 ${defaultBgStyle}`;
      }
      if (hasInvalidRelation(task)) {
        return "text-red-500 bg-red-500/30 transition-colors hover:bg-red-500/40 active:bg-red-500/50";
      }

      return `text-mist-400 ${defaultBgStyle}`;
    },
    [isRelated, hasInvalidRelation],
  );

  const deriveIconClickAction = useCallback(
    (task: (typeof allTasks)[number]) => {
      if (isRelated(task) || hasInvalidRelation(task)) {
        return () => {
          mutate({
            kind: "editTask",
            id: task.id,
            command: { kind: "deleteElement" },
          });
        };
      }

      return () => {
        mutate({
          kind: "editTask",
          id: task.id,
          command: { kind: "setElement", element_id: element.id },
        });
      };
    },
    [mutate, element.id, isRelated, hasInvalidRelation],
  );

  // タスクの所属状態を判定する関数等 .<<<---

  const isEmpty = isFiltering
    ? allTasks.filter((_, idx) => relativeFilter[idx]).length === 0
    : allTasks.length === 0;

  return {
    hasInvalidRelation,
    deriveRelationIcon,
    deriveRelationIconColor,
    deriveIconClickAction,
    isEmpty,
    allTasks,
    mutate,
    relativeFilter,
  };
}
