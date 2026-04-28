import { OpInfoAndHandler } from "..";
import TrainTypeAndName from "./Running/TrainTypeAndName";
import Modal from "react-modal";
import { useState } from "react";

export default function Running({
  dispInfo,
  availableActions,
  runAction,
}: OpInfoAndHandler<"running">) {
  Modal.setAppElement("#root");
  const trainPath = dispInfo.trainPath;
  const isSegment = dispInfo.timelineElement.type === "segment";
  const isLastElement = dispInfo.followingTimelineElements.length === 0;
  const [killModalIsOpen, setKillModalIsOpen] = useState(false);

  return (
    <section className="run-section flex min-h-full flex-col gap-20">
      <header className="run-header glass glass-top-edge flex flex-row items-center justify-between gap-4 px-4 pt-2 pb-4">
        <div className="train-type-and-name">
          <h1>{TrainTypeAndName(trainPath.trainType, trainPath.name)}</h1>
        </div>
        <div className="h-10 w-10 bg-black md:bg-white lg:bg-amber-400 xl:bg-fuchsia-700 2xl:bg-red-600"></div>
        <div className="kill-button">
          <button
            disabled={!availableActions.has("kill")}
            onClick={() => setKillModalIsOpen(true)}
          >
            ✕
          </button>
          <Modal
            isOpen={killModalIsOpen}
            onRequestClose={() => setKillModalIsOpen(false)}
            contentLabel="kill"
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
                  runAction({ kind: "kill", params: {} });
                  setKillModalIsOpen(false);
                }}
              >
                はい
              </button>
              <button onClick={() => setKillModalIsOpen(false)}>いいえ</button>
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
                  ? dispInfo.timelineElement.name
                  : dispInfo.followingTimelineElements[0]?.name}
              </span>
              <span className="inline-block basis-1/5 text-center text-xl font-medium">
                {isLastElement || (isSegment ? "です" : "")}
              </span>
            </h2>
          </div>

          <div className="timer-and-task-list flex flex-row gap-4">
            <div className="timer basis-2/3 rounded-xl bg-white/50 p-5">
              {availableActions.has("next") && (
                <button onClick={() => runAction({ kind: "next", params: {} })}>
                  {isLastElement ? "Finish!" : isSegment ? "完了！" : "出発！"}
                </button>
              )}
              {availableActions.has("delay") && (
                <button
                  onClick={() =>
                    alert(
                      "遅延させる処理をここに実装。モーダルを開いて遅延分数を選択するタイプか、一律一分にして連打タイプ化は要検討",
                    )
                  }
                >
                  遅延
                </button>
              )}
            </div>

            <div className="task-list basis-1/3 rounded-xl bg-white/50 p-5">
              <ul>
                {dispInfo.tasks.map((task) => (
                  <li key={task.id}>
                    <button
                      className="text-xl"
                      onClick={() =>
                        runAction({
                          kind: "completeTask",
                          params: { taskId: task.id },
                        })
                      }
                      disabled={(() => {
                        const action = availableActions.get("completeTask");
                        if (task.status.status === "completed") {
                          return true;
                        }
                        if (action?.type == "completeTask") {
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
