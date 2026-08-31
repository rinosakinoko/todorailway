import { TimelineElementEditCommandForm } from "../../../../../bindings/contracts";

import TimelineElementHeader from "./TimelineElementHeader";
import TimelineElementArticle from "./TimelineElementArticle";
import { TimelineElementProvider } from "./TimelineElementContext";

import { useMemo } from "react";
import { useTrainPath } from "./useTrainPath";
import { useScheduleEditInfo } from "../../infoStore";
import { AnimatePresence, motion } from "framer-motion";

export default function TimelineElement({
  elemId,
  pathId,
  dragHandle,
  isFirst,
}: {
  elemId: string;
  pathId: string;
  dragHandle: React.ReactNode;
  isFirst?: boolean;
}) {
  const scheduleWarnings = useScheduleEditInfo((i) => i.warnings);
  const {
    mutateTrainPath,
    view: pathView,
    warningsFilter: pathWarningsFilter,
  } = useTrainPath(pathId);
  const warnings = useMemo(() => {
    return scheduleWarnings
      .filter(pathWarningsFilter)
      .flatMap((w) => w.details)
      .filter(
        (w): w is Extract<typeof w, { kind: "timelineElement" }> =>
          w.kind === "timelineElement" && w.id === elemId,
      )
      .flatMap((w) => w.details);
  }, [pathWarningsFilter, scheduleWarnings]);

  const view = useMemo(() => {
    return pathView?.view.timelineElements.find((el) => el.id === elemId);
  }, [pathView?.view.timelineElements, elemId]);

  const mutateTimeElem = useMemo(() => {
    return async (command: TimelineElementEditCommandForm) => {
      await mutateTrainPath({
        kind: "editTimelineElement",
        id: elemId,
        command,
      });
    };
  }, [mutateTrainPath, elemId]);

  const deleteTimeElem = useMemo(() => {
    return async () => {
      await mutateTrainPath({
        kind: "removeTimelineElement",
        id: elemId,
      });
    };
  }, [mutateTrainPath, elemId]);

  if (!view) return <></>;

  return (
    <AnimatePresence>
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        exit={{ opacity: 0, y: -20 }}
      >
        <TimelineElementProvider
          view={view}
          warnings={warnings}
          mutateTimeElem={mutateTimeElem}
          deleteTimeElem={deleteTimeElem}
        >
          <section className="relative">
            {/* --- ドラッグハンドル --- */}
            <div className="absolute z-30 flex h-full flex-col items-center justify-center pl-1">
              {dragHandle}
            </div>
            {/* --- 路線図風のライン --- */}
            <div
              className={`absolute -bottom-8 left-10 z-10 w-5 rounded-b-full bg-cyan-400 ${isFirst ? "top-4 rounded-t-full" : "-top-2 rounded-t-full"}`}
            />
            <div className="absolute bottom-5.5 left-10 z-20 h-5 w-5 rounded-full border-4 border-cyan-400 bg-white" />
            {/* --- ここから下は、TimelineElementの中身 --- */}
            <div className="relative z-0 flex w-full flex-col gap-3 rounded-lg bg-white/60 p-5 pl-20">
              <TimelineElementHeader />
              <TimelineElementArticle />
            </div>
          </section>
        </TimelineElementProvider>
      </motion.div>
    </AnimatePresence>
  );
}
