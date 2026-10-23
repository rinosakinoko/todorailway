import { SortableItem, SortableList } from "../../components";
import {
  InlineTextEditor,
  TextInputWithAction,
} from "../../components/inlineEditor";
import { Link, OctagonX, Plus, Trash2, Unlink } from "lucide-react";
import { useScheduleEditInfo } from "../infoStore";
import { useCallback, useMemo } from "react";
import { useTask } from "../hooks/useTask";
import { AlertIcon } from "../../utils/AlertIcon";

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
  const tasks = useScheduleEditInfo((s) => s.view.tasks);
  const mutate = useScheduleEditInfo((_, m) => m);

  if (tasks.length === 0) {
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
            {(handle) => <TaskListItem taskId={t.id} dragHandle={handle} />}
          </SortableItem>
        </div>
      ))}
    </SortableList>
  );
}
function TaskListItem({
  taskId,
  dragHandle,
}: {
  taskId: string;
  dragHandle: React.ReactNode;
}) {
  const { view, mutateTask, deleteTask, hasWarning } = useTask(taskId);

  const changeRelation = useCallback(() => {
    mutateTask({ kind: "deleteElement" });
  }, [mutateTask]);

  const hasInvalidRelation = hasWarning("hasInvalidElementId");
  const isOrphan = !view?.elementId;

  const relationIcon = useMemo(() => {
    if (isOrphan) {
      return <Unlink size={16} />;
    }
    if (hasInvalidRelation) {
      return <OctagonX size={16} strokeWidth={3} />;
    }

    return <Link size={16} />;
  }, [isOrphan, hasInvalidRelation]);

  const relationIconColor = useMemo(() => {
    const defaultBgStyle =
      "bg-white/10 transition-colors hover:bg-white/20 active:bg-white/30";

    if (isOrphan) {
      return defaultBgStyle;
    }
    if (hasInvalidRelation) {
      const style =
        "text-red-500 bg-red-500/30 transition-colors hover:bg-red-500/40 active:bg-red-500/50";
      return style;
    }
    return defaultBgStyle;
  }, [isOrphan, hasInvalidRelation]);

  if (!view) return;
  return (
    <div className="py-1">
      <article className="flex w-full flex-row items-center justify-between gap-2 rounded-md bg-mist-800 p-2">
        <div className="flex w-full flex-row items-center gap-2">
          <div>{dragHandle}</div>
          <div>
            <button
              type="button"
              onClick={changeRelation}
              className={`rounded-md p-2 ${relationIconColor}`}
            >
              {relationIcon}
            </button>
          </div>
          <div className="flex w-full flex-col gap-1">
            <div className="flex w-full flex-row items-center gap-2">
              <h5 className="w-full">
                <InlineTextEditor
                  id={view.id}
                  value={view.title}
                  onConfirm={(title) => mutateTask({ kind: "setTitle", title })}
                  className="w-full rounded-md border-none p-2 outline-none focus:bg-mist-700"
                />
              </h5>
            </div>
            {hasInvalidRelation && (
              <span className="inline-flex flex-row items-center justify-center gap-2 rounded-md border-3 border-red-500/50 px-2">
                <AlertIcon />
                <p className="text-sm">削除または所属先を変更してください</p>
              </span>
            )}
          </div>
        </div>
        <button
          type="button"
          onClick={async () => {
            await deleteTask();
          }}
          className="rounded-md bg-red-700/50 p-2 text-red-600 transition-colors hover:bg-red-700/80 active:bg-red-700/90"
        >
          <Trash2 size={16} />
        </button>
      </article>
    </div>
  );
}
