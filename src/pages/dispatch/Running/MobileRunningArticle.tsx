import { AvailableCommands, RunningView } from "..";
import { DispatchMutation } from "../../../backend/useToDoRailway";
import { BottomNavBar } from "../../../components/BottomNavBar";
import { ActiveTimelineElement } from "./ActiveTimelineElement";

import { MobileProgressBar } from "./ProgressBar";
import { t } from "i18next";
import { useState } from "react";
import { FollowingTimelineElement } from "./FollowingTimelineElement";
import { TaskList } from "./TaskList";
import { AnimatePresence, motion } from "motion/react";

export function MobileRunningArticle({
  view,
  mutation,
}: {
  view: RunningView;
  availableCommands: AvailableCommands;
  mutation: DispatchMutation;
}) {
  const [page, setPage] = useState<"trainPath" | "tasks">("trainPath");

  const mode = view.activatedTimelineElement.bufferStarted
    ? "buffer"
    : "segment";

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
        <AnimatePresence mode="wait">
          {page === "trainPath" && (
            <motion.div
              initial={{ opacity: 0, x: -50 }}
              animate={{ opacity: 1, x: 0 }}
              exit={{ opacity: 0, x: -50 }}
              key={"trainPath"}
            >
              <FollowingTimelineElement
                elems={view.followingTimelineElements}
              />
            </motion.div>
          )}

          {page === "tasks" && (
            <motion.div
              initial={{ opacity: 0, x: 50 }}
              animate={{ opacity: 1, x: 0 }}
              exit={{ opacity: 0, x: 50 }}
              key={"tasks"}
            >
              <TaskList
                tasks={view.tasks}
                elemId={view.activatedTimelineElement.id}
                mutation={mutation}
              />
            </motion.div>
          )}
        </AnimatePresence>

        <ActiveTimelineElement
          view={view.activatedTimelineElement}
          mutation={mutation}
          mode={mode}
        />
        <MobileProgressBar
          segStartedSec={view.activatedTimelineElement.segmentStarted}
          segEndSec={view.activatedTimelineElement.bufferStart}
          segId={view.activatedTimelineElement.id}
          done={!!view.activatedTimelineElement.bufferStarted}
        />
      </div>
      <BottomNavBar>
        <div className="flex h-10 flex-row items-center justify-around gap-4">
          <button onClick={() => setPage("trainPath")}>
            {t("dispatch.trainPath")}
          </button>
          <button onClick={() => setPage("tasks")}>
            {t("dispatch.tasks")}
          </button>
        </div>
      </BottomNavBar>
    </div>
  );
}
