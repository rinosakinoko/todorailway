import { useCallback, useState } from "react";
import { useScheduleEditInfo } from "../../../infoStore";
import { DeepReadonly } from "../../../../../../utils/customUtilityTypes";
import {
  DraftScheduleWarning,
  TrainPathEditCommandForm,
} from "../../../../../../bindings/contracts";
import { Mutator } from "../../..";
import { DrawerControls } from "../../../../../../components/PageWithDrawer";
import { SortableItem, SortableList } from "../../../../components";
import {
  deriveSegmentAndBufferDurationSecFromTrainType,
  deriveTrainTypeBgColor,
  deriveTrainTypeColor,
  TrainTypeSelect,
} from "../../../../../../utils/trainTypes";
import { secToMin } from "../../../../../../utils/time";
import {
  InlineTextEditor,
  TextInputWithAction,
} from "../../../../components/inlineEditor";
import { ChevronRight, Plus, Trash2 } from "lucide-react";
import { AnimatePresence, motion } from "motion/react";
import { TimelineElementDetail } from "./TimelineElementDetail";
import { Accordion } from "../../../../../../components/Accordion";
import { AlertIcon } from "../../../../utils/AlertIcon";

export function TrainPath({
  pathId,
  dragHandle,
  drawerControls,
}: {
  pathId: string;
  dragHandle: React.ReactNode;
  drawerControls: DrawerControls;
}) {
  const {
    view,
    warningsFilter,
    mutateTrainPath,
    deleteTrainPath,
    isElemListOpen,
    toggleElemListOpen,
  } = useTrainPath(pathId);
  const scheduleWarnings = useScheduleEditInfo((s) => s.warnings);

  if (!view) return;

  const warnings = scheduleWarnings
    .filter((w) => warningsFilter(w))
    .filter((w) => w.id === pathId)
    .map((w) => w.details.map((d) => d.kind))
    .flat();
  const warningsCount = warnings.length;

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
      className={`relative flex flex-col overflow-hidden rounded-md transition-colors ${deriveTrainTypeBgColor(path.trainType)} `}
    >
      <header className="flex w-full flex-row items-center justify-between gap-2 bg-mist-800 p-2">
        <div className="flex w-full flex-row items-center justify-start gap-2">
          <div>{dragHandle}</div>
          <div className="flex w-full flex-row items-center justify-start gap-4">
            <p>
              <TrainTypeSelect
                className={`${deriveTrainTypeColor(path.trainType)} w-20 rounded-sm px-2 py-0.5 font-bold`}
                exclude={["extra"]}
                value={path.trainType}
                onChange={(trainType) =>
                  mutateTrainPath({
                    kind: "setTrainType",
                    train_type: trainType,
                  })
                }
              />
            </p>
            <h3 className="w-full text-xl font-bold">
              <InlineTextEditor
                value={path.name}
                onConfirm={(name) => mutateTrainPath({ kind: "setName", name })}
                className="w-full rounded-md border-none p-2 outline-none focus:bg-mist-700"
              />
            </h3>
          </div>
        </div>
        {warningsCount > 0 && !warnings.includes("emptyTrainPath") && (
          <AlertIcon />
        )}
        <div>
          <button
            type="button"
            onClick={() => toggleElemListOpen()}
            className="relative rounded-md p-2 hover:bg-mist-700 active:bg-mist-600"
          >
            <ChevronRight
              strokeWidth={3}
              className={`${isElemListOpen ? "rotate-90" : ""} transition-transform`}
            />
            {warningsCount > 0 && !isElemListOpen && (
              <div className="absolute top-0 left-0 h-full w-full animate-ping rounded-md bg-white/30" />
            )}
          </button>
        </div>
      </header>
      <Accordion isOpen={isElemListOpen}>
        <div className={`flex flex-col gap-8 p-4 pt-12`}>
          {warnings.includes("invalidTotalDuration") &&
            !warnings.includes("emptyTrainPath") && (
              <div className="flex flex-row items-center justify-center gap-2 rounded-md border-3 border-red-500/50 p-2">
                <AlertIcon />
                <p className="text-lg font-bold">
                  1分以上24時間以内で指定してください
                </p>
              </div>
            )}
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
                              <span
                                className={`line-clamp-1 text-xl font-bold`}
                              >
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
            <AnimatePresence>
              <motion.div
                className="flex flex-row items-center gap-2 rounded-md bg-mist-800 p-2"
                animate={
                  warnings.includes("emptyTrainPath")
                    ? { opacity: [1, 0.5] }
                    : { opacity: 1 }
                }
                transition={{
                  duration: 1,
                  ease: "linear",
                  repeat: Infinity,
                  repeatType: "mirror",
                }}
              >
                <Plus size={25} strokeWidth={3} />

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
              </motion.div>
            </AnimatePresence>
            <div className="flex flex-row justify-end">
              <button
                onClick={() => {
                  deleteTrainPath();
                  drawerControls.closeDrawer();
                }}
                className="rounded-md bg-red-700/50 p-2 text-red-600 transition-colors hover:bg-red-700/80 active:bg-red-700/90"
              >
                <Trash2 size={16} />
              </button>
            </div>
          </div>
        </div>
      </Accordion>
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

  const [isElemListOpen, setIsElemListOpen] = useState(false);
  const toggleElemListOpen = useCallback(() => {
    setIsElemListOpen((prev) => !prev);
  }, []);

  return {
    view,
    warningsFilter,
    mutateTrainPath,
    deleteTrainPath,
    isElemListOpen,
    toggleElemListOpen,
  };
}
