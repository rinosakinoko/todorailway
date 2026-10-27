import { AvailableCommands, RunningView } from "..";
import { DispatchMutation } from "../../../backend/useToDoRailway";
import { ActiveTimelineElement } from "./components/ActiveTimelineElement";
import { FollowingTimelineElement } from "./components/FollowingTimelineElement";
import { TaskList } from "./components/TaskList";
import { RunningHeader } from "./components/Header";
import { DesktopProgressBar } from "./components/ProgressBar";
import { Yabane } from "./components/Yabane";

export function DesktopRunningContents({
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

  return (
    <>
      <RunningHeader view={view.trainPath} mutation={mutation} />
      <section className="relative flex h-full w-full shrink-0 flex-row items-center justify-around gap-2">
        <DesktopProgressBar
          segStartedSec={view.activatedTimelineElement.segmentStarted}
          segEndSec={view.activatedTimelineElement.bufferStart}
          segId={view.activatedTimelineElement.id}
          done={!!view.activatedTimelineElement.bufferStarted}
          trainType={view.trainPath.trainType}
        />
        <article className="relative flex h-full w-3/6 flex-row items-center justify-center gap-3 p-3">
          <div
            className={`absolute z-[-999] min-h-full w-full ${mode === "buffer" ? "hidden" : ""}`}
          >
            <div className="yabane-container">
              <Yabane />
              <Yabane />
              <Yabane />
              <Yabane />
              <Yabane />
            </div>
          </div>
          <div className="flex w-full flex-col">
            <FollowingTimelineElement elems={view.followingTimelineElements} />
            <ActiveTimelineElement
              view={view.activatedTimelineElement}
              tasks={view.tasks}
              mutation={mutation}
              mode={mode}
            />
          </div>
        </article>
        <article className="max-h-full w-2/6 overflow-auto pb-10">
          <TaskList
            tasks={view.tasks}
            elemId={view.activatedTimelineElement.id}
            mutation={mutation}
          />
        </article>
      </section>
    </>
  );
}
