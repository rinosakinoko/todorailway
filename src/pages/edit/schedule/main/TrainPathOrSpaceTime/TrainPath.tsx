import { useCallback, useState } from "react";
import { useScheduleEditInfo } from "../../infoStore";
import { DeepReadonly } from "../../../../../utils/customUtilityTypes";
import {
  DraftScheduleWarning,
  DraftTimelineElementView,
  TrainPathEditCommandForm,
} from "../../../../../bindings/contracts";
import { Mutator } from "../..";
import { DrawerControls } from "../../../../../components/PageWithDrawer";
import { SortableItem, SortableList } from "../../../components";
import {
  deriveSegmentAndBufferDurationSecFromTrainType,
  deriveTrainTypeBgColor,
  deriveTrainTypeColor,
  TrainTypeSelect,
} from "../../../../../utils/trainTypes";
import { minToSec, secToMin } from "../../../../../utils/time";
import {
  InlineMinutesEditor,
  InlineTextEditor,
  TextInputWithAction,
} from "../../../components/inlineEditor";
import { Plus, Trash2 } from "lucide-react";
import { AnimatePresence, motion } from "motion/react";

export function TrainPath({
  pathId,
  dragHandle,
  drawerControls,
}: {
  pathId: string;
  dragHandle: React.ReactNode;
  drawerControls: DrawerControls;
}) {
  const { view, warningsFilter, mutateTrainPath, deleteTrainPath } =
    useTrainPath(pathId);

  if (!view) return;

  type SortFn = Parameters<typeof SortableList>[0]["sortFn"];
  const sortFn: SortFn = async ({ from, to }, options) => {
    await mutateTrainPath(
      {
        kind: "reorderTimelineElement",
        from_index: from,
        to_index: to,
      },
      options,
    );
  };
  const duration = deriveSegmentAndBufferDurationSecFromTrainType(
    view.view.trainType,
  );
  const path = view.view;
  return (
    <article
      className={`flex flex-col gap-4 overflow-hidden rounded-md transition-colors ${deriveTrainTypeBgColor(path.trainType)}`}
    >
      <header className="flex flex-row items-center gap-2 bg-mist-800 p-2">
        <div>{dragHandle}</div>
        <div className="flex flex-row items-center justify-start gap-4">
          <p>
            <TrainTypeSelect
              className={`${deriveTrainTypeColor(path.trainType)} w-20 rounded-sm px-2 py-0.5 font-bold`}
              exclude={["extra"]}
              value={path.trainType}
              onChange={(trainType) =>
                mutateTrainPath({ kind: "setTrainType", train_type: trainType })
              }
            />
          </p>
          <h3 className="text-xl font-bold">{path.name}</h3>
        </div>
      </header>
      <div className="flex flex-col gap-8 p-4 pt-12">
        <AnimatePresence>
          <SortableList sortFn={sortFn}>
            {path.timelineElements.map((element, index) => (
              <SortableItem id={element.id} key={element.id} index={index}>
                {(handle) => (
                  <motion.div key={element.id} className="py-2">
                    <div
                      className={`pl-2" flex w-full flex-row items-center gap-2 rounded-md bg-mist-800 ${drawerControls.isOpen && drawerControls.id !== element.id ? "opacity-30" : "opacity-100"} `}
                    >
                      <div className="pr-2">{handle}</div>
                      <button
                        className="flex w-full flex-row justify-start gap-4 rounded-md p-2 hover:bg-mist-700 active:bg-mist-600"
                        type="button"
                        onClick={() => {
                          drawerControls.openDrawer(
                            element.id,
                            <TimelineElementDetail
                              drawerControls={drawerControls}
                              mutateTrainPath={mutateTrainPath}
                              element={element}
                            />,
                          );
                        }}
                      >
                        <div className="flex w-16 flex-col gap-2 text-right text-ellipsis">
                          <p className="flex flex-row items-end justify-end gap-1">
                            <span className={`line-clamp-1 text-xl font-bold`}>
                              {secToMin(element.segmentSec)}
                            </span>
                            <span className="text-sm text-mist-400">分</span>
                          </p>
                          <p className="flex flex-row items-end justify-end gap-1">
                            <span
                              className={`line-clamp-1 text-lg font-bold text-mist-400`}
                            >
                              {secToMin(element.bufferSec)}
                            </span>
                            <span className="text-sm text-mist-400">分</span>
                          </p>
                        </div>
                        <div className="route-line-decoration relative w-5">
                          {/* --- 路線図風のライン --- >>>>  */}
                          <div
                            className={`absolute -top-8 -bottom-8 left-0 z-10 w-5 rounded-t-full rounded-b-full ${deriveTrainTypeColor(path.trainType)}`}
                          />
                          <div className="absolute bottom-1 left-0.5 z-20 h-4 w-4 rounded-full border-4 bg-white" />
                          {/* --- 路線図風のライン --- <<<<  */}
                        </div>

                        <div className="w-4/6 text-left">
                          {/*学習メモ：一行表示かつ省略をスル場合は、text-nowrapではなく、line-champ-1とtext-ellipsisを併用する！ text-nowrapを使用すると、テキストがはみ出る*/}
                          <h4 className="line-clamp-1 text-xl font-bold text-ellipsis">
                            {element.name}
                          </h4>
                        </div>
                      </button>
                    </div>
                  </motion.div>
                )}
              </SortableItem>
            ))}
          </SortableList>
        </AnimatePresence>
        <div className="flex flex-col gap-4">
          <div className="flex flex-row items-center gap-2 rounded-md bg-mist-800 p-2">
            <Plus />
            <TextInputWithAction
              placeholder="集中区間名を入力して新規追加"
              onConfirm={(name) =>
                mutateTrainPath({
                  kind: "pushTimelineElement",
                  name,
                  segment_duration_sec: duration.segment,
                  buffer_duration_sec: duration.buffer,
                })
              }
            />
          </div>
          <div className="flex flex-row justify-end">
            <button
              onClick={() => deleteTrainPath()}
              className="rounded-md bg-red-700/50 p-2 text-red-600 transition-colors hover:bg-red-700/80 active:bg-red-700/90"
            >
              <Trash2 size={16} />
            </button>
          </div>
        </div>
      </div>
    </article>
  );
}

function useTrainPath(pathId: string) {
  const view = useScheduleEditInfo((s) =>
    s.view.trainPaths.find(
      (p): p is Extract<typeof p, { kind: "trainPath" }> =>
        p.kind === "trainPath" && p.view.trainPathId === pathId,
    ),
  );

  const warningsFilter = useCallback(
    (
      w: DeepReadonly<DraftScheduleWarning>,
    ): w is Extract<typeof w, { kind: "trainPath" }> =>
      w.kind === "trainPath" && w.id === pathId,
    [pathId],
  );

  const mutateSchedule = useScheduleEditInfo((_, m) => m);
  const mutateTrainPath: Mutator<TrainPathEditCommandForm> = useCallback(
    async (command: TrainPathEditCommandForm) => {
      await mutateSchedule({ kind: "editTrainPath", id: pathId, command });
    },
    [mutateSchedule, pathId],
  );
  const deleteTrainPath = useCallback(async () => {
    await mutateSchedule({ kind: "removeTrainPath", id: pathId });
  }, [mutateSchedule, pathId]);

  return {
    view,
    warningsFilter,
    mutateTrainPath,
    deleteTrainPath,
  };
}

function TimelineElementDetail({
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
