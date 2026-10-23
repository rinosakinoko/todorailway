import { useCallback } from "react";
import { DrawerControls } from "../../../components/PageWithDrawer";
import { useTemplateTrainPathEditInfo } from "./infoStore";
import { SortableItem, SortableList } from "../components";
import {
  deriveSegmentAndBufferDurationSecFromTrainType,
  deriveTrainTypeBgColor,
  deriveTrainTypeColor,
} from "../../../utils/trainTypes";
import { AlertIcon } from "../utils/AlertIcon";
import { AnimatePresence, motion } from "framer-motion";
import { secToMin } from "../../../utils/time";
import { Plus } from "lucide-react";
import { TextInputWithAction } from "../components/inlineEditor";
import { TemplateTimelineElementDetail } from "./TemplateTimelineElementDetail";

export function TemplateTrainPath({
  drawerControls,
}: {
  drawerControls: DrawerControls;
}) {
  const view = useTemplateTrainPathEditInfo((i) => i.view);
  const warnings = useTemplateTrainPathEditInfo((i) => i.warnings);
  const mutate = useTemplateTrainPathEditInfo((_, m) => m);
  const hasWarning = useCallback(
    (kind: (typeof warnings)[number]["kind"]) => {
      return warnings.some((w) => w.kind === kind);
    },
    [warnings],
  );

  const hasElemWarnings = useCallback(
    (elemIdKey: string) => {
      return warnings.some(
        (w) => w.kind === "timelineElement" && w.id_key === elemIdKey,
      );
    },
    [warnings],
  );

  if (!view) return;

  type SortFn = Parameters<typeof SortableList>[0]["sortFn"];
  const sortFn: SortFn = async ({ from, to }, options) => {
    await mutate(
      {
        kind: "reorderTimelineElement",
        from_index: from,
        to_index: to,
      },
      options,
    );
  };
  const duration = deriveSegmentAndBufferDurationSecFromTrainType(
    view.trainType,
  );

  return (
    <article
      className={`relative flex min-h-screen w-full flex-col items-center justify-center overflow-hidden transition-colors ${deriveTrainTypeBgColor(view.trainType)} `}
    >
      <div className={`flex w-full max-w-150 flex-col gap-8 p-4 pt-12`}>
        {hasWarning("invalidTotalDuration") &&
          !hasWarning("emptyTrainPath") && (
            <div className="flex flex-row items-center justify-center gap-2 rounded-md border-3 border-red-500/50 p-2">
              <AlertIcon />
              <p className="text-lg font-bold">
                1分以上24時間以内で指定してください
              </p>
            </div>
          )}
        <AnimatePresence>
          <SortableList sortFn={sortFn}>
            {view.timelineElements.map((element, index) => (
              <SortableItem
                id={element.idKey}
                key={element.idKey}
                index={index}
              >
                {(handle) => (
                  <motion.div key={element.idKey} className="py-2">
                    <div
                      className={`pl-2" flex w-full flex-row items-center gap-2 rounded-md bg-mist-800 ${drawerControls.isOpen && drawerControls.id !== element.idKey ? "opacity-30" : "opacity-100"} `}
                    >
                      <div className="pr-2">{handle}</div>
                      <button
                        className="flex w-full flex-row justify-start gap-4 rounded-md p-2 hover:bg-mist-700 active:bg-mist-600"
                        type="button"
                        onClick={() => {
                          drawerControls.openDrawer(
                            element.idKey,
                            <TemplateTimelineElementDetail
                              elemIdKey={element.idKey}
                              closeDrawer={drawerControls.closeDrawer}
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
                            className={`absolute -top-8 -bottom-8 left-0 z-10 w-5 rounded-t-full rounded-b-full ${deriveTrainTypeColor(view.trainType)}`}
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
                        {hasElemWarnings(element.idKey) && (
                          <div>
                            <AlertIcon />
                          </div>
                        )}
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
                hasWarning("emptyTrainPath")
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
                  mutate({
                    kind: "pushTimelineElement",
                    name,
                    segment_duration_sec: duration.segment,
                    buffer_duration_sec: duration.buffer,
                  })
                }
              />
            </motion.div>
          </AnimatePresence>
        </div>
      </div>
    </article>
  );
}
