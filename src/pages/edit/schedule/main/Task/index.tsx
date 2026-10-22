import { SortableItem, SortableList } from "../../../components";
import {
  InlineTextEditor,
  TextInputWithAction,
} from "../../../components/inlineEditor";
import { Link, OctagonX, Plus, Trash2, Unlink } from "lucide-react";
import { useScheduleEditInfo } from "../../infoStore";
import { useCallback } from "react";

export function Task() {
  const mutate = useScheduleEditInfo((_, m) => m);

  return (
    <div className="flex h-full max-h-full flex-col gap-2">
      <div className="flex flex-row items-center gap-2 rounded-md bg-black p-2">
        <Plus />
        <TextInputWithAction
          placeholder="タスク名を入力して新規追加"
          onConfirm={(title) => mutate({ kind: "pushTask", title })}
        />
      </div>
      <div className="flex h-full max-h-full flex-col gap-2 overflow-auto rounded-md bg-black p-2">
        <TasksList />
      </div>
    </div>
  );
}

function TasksList() {
  const {
    tasks,
    isEmpty,
    deriveIconClickAction,
    deriveRelationIcon,
    deriveRelationIconColor,
    hasInvalidRelation,
    mutate,
  } = useTaskList();

  if (isEmpty) {
    return (
      <div className="flex flex-col items-center justify-center gap-2 rounded-md p-4">
        <p className="text-mist-500">タスクはありません</p>
      </div>
    );
  }
  return (
    <SortableList
      sortFn={({ from, to }) =>
        mutate({
          kind: "reorderTask",
          from_index: from,
          to_index: to,
        })
      }
    >
      {tasks.map((t, idx) => (
        <div key={`${t.id}-${t.elementId}`}>
          <SortableItem id={t.id} key={`${t.id}-${t.elementId}`} index={idx}>
            {(handle) => (
              <div className="py-1">
                <article className="flex w-full flex-row items-center justify-between gap-2 rounded-md bg-mist-800 p-2">
                  <div className="flex w-full flex-row items-center gap-2">
                    <div>{handle}</div>
                    <div>
                      <button
                        type="button"
                        onClick={deriveIconClickAction(t)}
                        className={`rounded-md p-2 ${deriveRelationIconColor(t)}`}
                      >
                        {deriveRelationIcon(t)}
                      </button>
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

function useTaskList() {
  const tasks = useScheduleEditInfo((s) => s.view.tasks);
  const mutate = useScheduleEditInfo((_, m) => m);
  const warnings = useScheduleEditInfo((s) => s.warnings);
  const taskWarnings = warnings.filter((w) => w.kind === "task");

  // タスクの所属状態を判定する関数等 .--->>>

  const isOrphan = useCallback(
    (task: (typeof tasks)[number]) => !task.elementId,
    [],
  );
  const hasInvalidRelation = useCallback(
    (task: (typeof tasks)[number]) =>
      taskWarnings
        .filter((w) => w.id === task.id)
        .filter((w) =>
          w.details.map((d) => d.kind).includes("hasInvalidElementId"),
        ).length > 0,
    [taskWarnings],
  );
  const deriveRelationIcon = useCallback(
    (task: (typeof tasks)[number]) => {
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
    (task: (typeof tasks)[number]) => {
      const defaultBgStyle =
        "bg-white/10 transition-colors hover:bg-white/20 active:bg-white/30";

      if (hasInvalidRelation(task)) {
        return "text-red-500 bg-red-500/30 transition-colors hover:bg-red-500/40 active:bg-red-500/50";
      }

      return `text-mist-400 ${defaultBgStyle}`;
    },
    [hasInvalidRelation],
  );

  const deriveIconClickAction = useCallback(
    (task: (typeof tasks)[number]) => () => {
      mutate({
        kind: "editTask",
        id: task.id,
        command: { kind: "deleteElement" },
      });
    },
    [mutate],
  );

  // タスクの所属状態を判定する関数等 .<<<---

  const isEmpty = tasks.length === 0;

  return {
    hasInvalidRelation,
    deriveRelationIcon,
    deriveRelationIconColor,
    deriveIconClickAction,
    isEmpty,
    tasks,
    mutate,
  };
}
