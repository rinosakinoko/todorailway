import { OpInfoAndHandler } from "../Display";
import TrainTypeAndName from "./Running/TrainTypeAndName";

export default function Running({
  dispInfo,
  availableActions,
  runAction,
}: OpInfoAndHandler<"running">) {
  const trainPath = dispInfo.trainPath;

  const isSegment = dispInfo.timelineElement.type === "segment";

  const isLastElement = dispInfo.nextTimelineElement === null;
  return (
    <section className="after-departure-section">
      <header className="run-display-header">
        <h1>{TrainTypeAndName(trainPath.trainType, trainPath.name)}</h1>
        <button
          disabled={!availableActions.has("kill")}
          onClick={() => runAction({ kind: "kill", params: {} })}
        >
          Kill
        </button>
      </header>
      <div className="run-display-main-section">
        <h2>
          <span>{isLastElement || (isSegment ? "ただいま" : "つぎは")}</span>
          <span>
            {isSegment
              ? dispInfo.timelineElement.name
              : dispInfo.nextTimelineElement?.name}
          </span>
        </h2>
      </div>
      <div className="timer">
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
      <div className="task-list">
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
                    return !action.tasks.map((t) => t.id).includes(task.id);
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
    </section>
  );
}
