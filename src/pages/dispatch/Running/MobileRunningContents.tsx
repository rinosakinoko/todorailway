import { AvailableCommands, RunningView } from "..";
import { DispatchMutation } from "../../../backend/useToDoRailway";
import { BottomNavBar } from "../../../components/BottomNavBar";
import { ActiveTimelineElement } from "./components/ActiveTimelineElement";

import { MobileProgressBar } from "./components/ProgressBar";
import { t } from "i18next";
import { useState } from "react";
import { FollowingTimelineElement } from "./components/FollowingTimelineElement";
import { TaskList } from "./components/TaskList";
import { AnimatePresence, motion } from "motion/react";
import { RunningHeader } from "./components/Header";

export function MobileRunningContents({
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

  const uncompletedTaskCount = view.tasks.filter(
    (t) =>
      t.elementId === view.activatedTimelineElement.id &&
      t.status.status !== "completed",
  ).length;

  return (
    <>
      <RunningHeader view={view.trainPath} mutation={mutation} />
      <section className="relative flex h-full w-full max-w-md flex-col justify-start gap-2 pt-4 pb-20">
        <div
          className={`absolute -z-999 min-h-full w-full ${mode === "buffer" ? "hidden" : ""}`}
        >
          <div className="yabane-container">
            <div className="yabane" />
            <div className="yabane" />
            <div className="yabane" />
            <div className="yabane" />
            <div className="yabane" />
          </div>
        </div>

        <article className="flex h-full w-full max-w-md shrink-0 flex-col justify-start gap-3 p-3">
          <div className="h-6/12 overflow-auto">
            <AnimatePresence mode="wait">
              {page === "trainPath" && (
                <motion.section
                  className="flex h-full shrink-0 flex-col items-center justify-end"
                  initial={{ opacity: 0, x: -20 }}
                  animate={{ opacity: 1, x: 0 }}
                  exit={{ opacity: 0, x: -20 }}
                  key={"trainPath"}
                >
                  <FollowingTimelineElement
                    elems={view.followingTimelineElements}
                  />
                </motion.section>
              )}
              {page === "tasks" && (
                <motion.section
                  className="flex h-full shrink-0 flex-col items-center justify-end"
                  initial={{ opacity: 0, x: 20 }}
                  animate={{ opacity: 1, x: 0 }}
                  exit={{ opacity: 0, x: 20 }}
                  key={"tasks"}
                >
                  <TaskList
                    tasks={view.tasks}
                    elemId={view.activatedTimelineElement.id}
                    mutation={mutation}
                  />
                </motion.section>
              )}
            </AnimatePresence>
          </div>

          <ActiveTimelineElement
            view={view.activatedTimelineElement}
            tasks={view.tasks}
            mutation={mutation}
            mode={mode}
          />

          <MobileProgressBar
            segStartedSec={view.activatedTimelineElement.segmentStarted}
            segEndSec={view.activatedTimelineElement.bufferStart}
            segId={view.activatedTimelineElement.id}
            done={!!view.activatedTimelineElement.bufferStarted}
          />
        </article>
      </section>
      <BottomNavBar>
        <div className="flex h-10 w-full flex-row items-center justify-around gap-4">
          <button
            onClick={() => setPage("trainPath")}
            className={`${page === "trainPath" ? "bg-sky-500/50" : "text-white/50"} w-full rounded-md p-2 text-center font-bold transition-colors`}
          >
            {t("dispatch.trainPath")}
          </button>
          <button
            onClick={() => setPage("tasks")}
            className={`${page === "tasks" ? "bg-sky-500/50" : "text-white/50"} flex w-full flex-row items-center justify-center gap-2 rounded-md p-2 text-center font-bold transition-colors`}
          >
            {t("dispatch.tasks")}
            {uncompletedTaskCount > 0 && page !== "tasks" && (
              <span
                className={`inline-block h-6 w-6 rounded-full bg-sky-500 text-white`}
              >
                {uncompletedTaskCount > 9 ? "9+" : uncompletedTaskCount}
              </span>
            )}
          </button>
        </div>
      </BottomNavBar>
    </>
  );
}
