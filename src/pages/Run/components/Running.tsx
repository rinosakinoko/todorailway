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
  const isLastElement = dispInfo.nextTimelineElement === null;
  const [killModalIsOpen, setKillModalIsOpen] = useState(false);

  return (
    <section className="run-section min-h-full flex flex-col gap-20">
      <header className="run-header glass glass-top-edge  flex flex-row gap-4 justify-between items-center px-8 py-2">
        <div className="train-type-and-name">
          <h1>{TrainTypeAndName(trainPath.trainType, trainPath.name)}</h1>
        </div>
        <div className="kill-button">
          <button
            disabled={!availableActions.has("kill")}
            onClick={() => setKillModalIsOpen(true)}
          >
            Kill
          </button>
          <Modal
            isOpen={killModalIsOpen}
            onRequestClose={() => setKillModalIsOpen(false)}
            contentLabel="kill"
            className={
              "glass p-8 rounded-xl flex flex-col gap-4 items-center justify-center text-xl font-medium "
            }
            overlayClassName={
              " bg-black/40 fixed inset-0 flex items-center justify-center"
            }
          >
            <div className="flex flex-col items-center">
              <p>終了しますか？</p>
              <p>(データは保存されません)</p>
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
      <div className="run-main mx-4 ">
        <div className="run-main-inner glass  flex flex-col gap-20 p-8">
          <div className="your-are-here-section">
            <h2>
              <span>
                {isLastElement || (isSegment ? "ただいま" : "つぎは")}
              </span>
              <span>
                {isSegment
                  ? dispInfo.timelineElement.name
                  : dispInfo.nextTimelineElement?.name}
              </span>
            </h2>
          </div>

          <div className="timer-and-task-list flex flex-row gap-4">
            <div className="timer glass  basis-2/3">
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

            <div className="task-list glass basis-1/3">
              <ul>
                {dispInfo.tasks.map((task) => (
                  <li key={task.id}>
                    <p>
                      {task.title}
                      {task.status.status === "completed" ? "✅️" : ""}
                    </p>
                    <button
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
                      完了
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
