import TrainTypeAndName from "./Running/TrainTypeAndName";
import Modal from "react-modal";
import { useState } from "react";
import { AvailableCommands, RunningView } from "..";
import { DispatchMutation } from "../../../logic/useToDoRailway";
import { nowISOString } from "../../../utils/nowISOString";
import { findByKind, hasKind } from "../../../utils/commands";

export default function Running({
  view,
  availableCommands,
  mutation,
}: {
  view: RunningView;
  availableCommands: AvailableCommands;
  mutation: DispatchMutation;
}) {
  Modal.setAppElement("#root");
  const trainPath = view.trainPath;
  const isSegment = view.timelineElement.type === "segment";
  const isLastElement = view.followingTimelineElements.length === 0;
  const [closeModalIsOpen, setCloseModalIsOpen] = useState(false);

  return (
    <section className="run-section flex min-h-full flex-col gap-20">
      <header className="run-header glass glass-top-edge flex flex-row items-center justify-between gap-4 px-4 pt-2 pb-4">
        <div className="train-type-and-name">
          <h1>{TrainTypeAndName(trainPath.trainType, trainPath.name)}</h1>
        </div>
        <div className="h-10 w-10 bg-black md:bg-white lg:bg-amber-400 xl:bg-fuchsia-700 2xl:bg-red-600"></div>
        <div className="kill-button">
          <button
            disabled={!hasKind(availableCommands, "temporarilyClose")}
            onClick={() => setCloseModalIsOpen(true)}
          >
            ✕
          </button>
          <Modal
            isOpen={closeModalIsOpen}
            onRequestClose={() => setCloseModalIsOpen(false)}
            contentLabel="temporarily close"
            className={
              "glass backdrop flex flex-col items-center justify-center gap-4 rounded-xl p-8 text-xl font-medium"
            }
            overlayClassName={
              "bg-white/10 backdrop-blur-xs fixed inset-0 flex items-center justify-center"
            }
          >
            <div className="flex flex-col items-center">
              <p>運転を打ち切りますか？</p>
              <p>(データは保存され、途中から再開できます。)</p>
            </div>
            <div className="flex flex-row justify-around gap-8">
              <button
                onClick={() => {
                  mutation.mutate({ kind: "temporarilyClose" });
                  setCloseModalIsOpen(false);
                }}
              >
                はい
              </button>
              <button onClick={() => setCloseModalIsOpen(false)}>いいえ</button>
            </div>
          </Modal>
        </div>
      </header>
      <div className="run-main mx-4">
        <div className="run-main-inner glass flex flex-col gap-20 p-10">
          <div className="your-are-here-section">
            <h2 className="flex flex-row items-center-safe justify-around gap-5">
              <span className="inline-block basis-1/5 text-center text-xl font-medium">
                {isLastElement || (isSegment ? "ただいま" : "つぎは")}
              </span>
              <span className="inline-block basis-3/5 rounded-xl bg-white/50 py-4 text-center text-4xl font-bold">
                {isSegment
                  ? view.timelineElement.name
                  : view.followingTimelineElements[0]?.name}
              </span>
              <span className="inline-block basis-1/5 text-center text-xl font-medium">
                {isLastElement || (isSegment ? "です" : "")}
              </span>
            </h2>
          </div>

          <div className="timer-and-task-list flex flex-row gap-4">
            <div className="timer basis-2/3 rounded-xl bg-white/50 p-5">
              {hasKind(availableCommands, "next") && (
                <button
                  onClick={() =>
                    mutation.mutate({ kind: "next", now: nowISOString() })
                  }
                >
                  {isLastElement ? "Finish!" : isSegment ? "完了！" : "出発！"}
                </button>
              )}
            </div>

            <div className="task-list basis-1/3 rounded-xl bg-white/50 p-5">
              <ul>
                {view.tasks.map((task) => (
                  <li key={task.id}>
                    <button
                      className="text-xl"
                      onClick={() =>
                        mutation.mutate({
                          kind: "completeTask",
                          taskId: task.id,
                          now: nowISOString(),
                        })
                      }
                      disabled={(() => {
                        const action = findByKind(
                          availableCommands,
                          "completeTask",
                        );
                        if (task.status.status === "completed") {
                          return true;
                        }
                        if (action?.kind === "completeTask") {
                          return !action.tasks
                            .map((t) => t.id)
                            .includes(task.id);
                        }
                        return true;
                      })()}
                    >
                      {task.title}
                      {task.status.status === "completed" ? "✅️" : ""}
                    </button>
                  </li>
                ))}
              </ul>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
