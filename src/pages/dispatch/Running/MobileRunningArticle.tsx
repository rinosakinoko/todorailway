import { AvailableCommands, RunningView } from "..";
import { DispatchMutation } from "../../../backend/useToDoRailway";
import { BottomNavBar } from "../../../components/BottomNavBar";
import { ActiveTimelineElement } from "./ActiveTimelineElement";
import { motion, AnimatePresence } from "framer-motion";
import { MobileProgressBar } from "./ProgressBar";
import { vi } from "vitest";

export function MobileRunningArticle({
  view,

  mutation,
}: {
  view: RunningView;
  availableCommands: AvailableCommands;
  mutation: DispatchMutation;
}) {
  const mode = view.activatedTimelineElement.bufferStarted
    ? "buffer"
    : "segment";

  const elemScaleStyles = ["scale-100", "scale-90", "scale-80"];

  return (
    <div className="relative flex h-full w-full max-w-md flex-col justify-start gap-2 pb-20">
      <div
        className={`absolute min-h-full w-full ${mode === "buffer" ? "hidden" : ""}`}
      >
        <div className="yabane-container">
          <div className="yabane" />
          <div className="yabane" />
          <div className="yabane" />
          <div className="yabane" />
          <div className="yabane" />
        </div>
      </div>
      <div className="flex h-full w-full max-w-md flex-col justify-end gap-8 p-3">
        <div className="flex flex-col-reverse items-center gap-8 p-1">
          <AnimatePresence mode="wait">
            {view.followingTimelineElements
              .slice(0, 2)
              .map((element, index) => (
                <motion.div
                  className={`w-5/6 rounded-lg bg-gray-700 p-4 font-bold text-white/70 ${elemScaleStyles[index]}`}
                  initial={{ opacity: 0, y: -20 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={{ opacity: 0, y: 20 }}
                  key={element.id}
                >
                  {element.name}
                </motion.div>
              ))}
            {view.followingTimelineElements.length > 2 && (
              <motion.div
                className={`w-5/6 rounded-lg bg-gray-700 p-4 font-bold text-white/70 ${elemScaleStyles[2]}`}
                initial={{ opacity: 0, y: -20 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: 20 }}
                key="third-element"
              />
            )}
          </AnimatePresence>
        </div>
        <ActiveTimelineElement
          view={view.activatedTimelineElement}
          mutation={mutation}
          mode={mode}
        />
        <div className="h-20">
          <MobileProgressBar
            segStartSec={view.activatedTimelineElement.segmentStart}
            segEndSec={view.activatedTimelineElement.bufferStart}
            segId={view.activatedTimelineElement.id}
            done={!!view.activatedTimelineElement.bufferStarted}
          />
        </div>
      </div>
      <BottomNavBar>
        <div className="h-10"></div>
      </BottomNavBar>
    </div>
  );
}
