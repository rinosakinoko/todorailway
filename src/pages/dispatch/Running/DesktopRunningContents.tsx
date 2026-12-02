import { AvailableCommands, RunningView } from "..";
import { DispatchMutation } from "../../../backend/useToDoRailway";
import { ActiveTimelineElement } from "./components/ActiveTimelineElement";
import { FollowingTimelineElement } from "./components/FollowingTimelineElement";
import { TaskList } from "./components/TaskList";
import { RunningHeader } from "./components/Header";
import { DesktopProgressBar } from "./components/ProgressBar";
import { RailwayGraphic } from "./components/RailwayGraphic";
import { nowISOString } from "../../../utils/time";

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
          <div className={`absolute z-[-999] min-h-full w-full`}>
            <RailwayGraphic shouldStopAnimation={mode === "buffer"} />
          </div>
          <div className="flex w-full flex-col gap-6 pb-20">
            <FollowingTimelineElement elems={view.followingTimelineElements} />
            <ActiveTimelineElement
              view={view.activatedTimelineElement}
              tasks={view.tasks}
              mode={mode}
            />
            <div className="flex w-full items-center justify-center gap-3">
              <button
                onClick={() =>
                  mutation.mutate({ kind: "progress", now: nowISOString() })
                }
                className="rounded-md bg-sky-600/60 px-6 py-2 text-xl transition-all hover:scale-105 hover:bg-sky-600/80 active:scale-95 active:bg-sky-600"
              >
                {mode === "segment" ? "到着！" : "出発！"}
              </button>
            </div>
          </div>
        </article>
        <article className="flex max-h-[80%] w-2/6 items-start justify-center overflow-auto">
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
