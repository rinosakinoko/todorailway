import { useScheduleEditInfo } from "../../../infoStore";
import {
  DraftTimelineElementView,
  TrainPathEditCommandForm,
} from "../../../../../../bindings/contracts";
import { Mutator } from "../../..";
import { DrawerControls } from "../../../../../../components/PageWithDrawer";
import { SortableItem, SortableList } from "../../../../components";
import { minToSec, secToMin } from "../../../../../../utils/time";
import {
  InlineMinutesEditor,
  InlineTextEditor,
  TextInputWithAction,
} from "../../../../components/inlineEditor";
import { Plus, Trash2 } from "lucide-react";

export function TimelineElementDetail({
  element,
  drawerControls,
  mutateTrainPath,
}: {
  element: DraftTimelineElementView;
  drawerControls: DrawerControls;
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
}) {
  const tasks = useScheduleEditInfo((s) => s.view.tasks);
  const mutate = useScheduleEditInfo((_, m) => m);

  return (
    <article
      className="flex max-h-full flex-col gap-8 overflow-auto p-4 pb-20"
      key={element.id}
    >
      <h4>
        <InlineTextEditor
          className="w-full rounded-md border-none bg-mist-700 p-2 text-2xl font-bold outline-none focus:bg-mist-600"
          value={element.name}
          onConfirm={(name) =>
            mutateTrainPath({
              kind: "editTimelineElement",
              id: element.id,
              command: { kind: "setName", name },
            })
          }
        />
      </h4>
      <p className="flex flex-col">
        <label htmlFor="segment-sec-input" className="text-sm">
          集中区間
        </label>
        <span className="flex flex-row items-end gap-2">
          <InlineMinutesEditor
            valueMin={secToMin(element.segmentSec)}
            onConfirm={(newMin) => {
              mutateTrainPath({
                kind: "editTimelineElement",
                id: element.id,
                command: {
                  kind: "segmentDuration",
                  duration_sec: minToSec(newMin),
                },
              });
            }}
            className="rounded-md border-none bg-mist-700 p-1 text-center text-xl font-bold outline-none focus:bg-mist-600"
            id="segment-sec-input"
          />
          <span className="text-sm">分</span>
        </span>
      </p>
      <p className="flex flex-col">
        <label htmlFor="buffer-sec-input" className="text-sm">
          バッファ区間
        </label>
        <span className="flex flex-row items-end gap-2">
          <InlineMinutesEditor
            valueMin={secToMin(element.bufferSec)}
            onConfirm={(newMin) => {
              mutateTrainPath({
                kind: "editTimelineElement",
                id: element.id,
                command: {
                  kind: "bufferDuration",
                  duration_sec: minToSec(newMin),
                },
              });
            }}
            className="rounded-md border-none bg-mist-700 p-1 text-center text-xl font-bold outline-none focus:bg-mist-600"
            id="buffer-sec-input"
          />
          <span className="text-sm">分</span>
        </span>
      </p>
      <div className="h-2/5 max-h-2/5">
        <p className="text-sm">チェックリスト</p>
        <div className="flex h-full max-h-full flex-col gap-4 overflow-auto rounded-md bg-black p-4">
          <div className="flex flex-row items-center gap-2 rounded-md bg-mist-800 p-2">
            <Plus />
            <TextInputWithAction
              placeholder="タスク名を入力して新規追加"
              onConfirm={(title) =>
                mutate({ kind: "pushTask", title, element_id: element.id })
              }
            />
          </div>
          <SortableList
            sortFn={({ from, to }) =>
              mutate({
                kind: "reorderTask",
                from_index: from,
                to_index: to,
              })
            }
          >
            {tasks
              .filter((t) => t.elementId === element.id)
              .map((t, index) => (
                <SortableItem id={t.id} key={t.id} index={index}>
                  {(handle) => (
                    <div className="py-2">
                      <article className="flex w-full flex-row items-center justify-between gap-2 rounded-md bg-mist-800 p-2">
                        <div className="flex flex-row items-center gap-2">
                          {handle}
                          <h5>{t.title}</h5>
                        </div>
                        <button
                          type="button"
                          onClick={async () => {
                            await mutate({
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
              ))}
          </SortableList>
        </div>
      </div>

      <div className="flex flex-row justify-end">
        <button
          type="button"
          onClick={async () => {
            await mutateTrainPath({
              kind: "removeTimelineElement",
              id: element.id,
            });
            drawerControls.closeDrawer();
          }}
          className="rounded-md bg-red-700/50 p-2 text-red-600 transition-colors hover:bg-red-700/80 active:bg-red-700/90"
        >
          <Trash2 size={16} />
        </button>
      </div>
    </article>
  );
}
