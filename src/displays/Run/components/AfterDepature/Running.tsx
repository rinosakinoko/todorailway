import { OpInfoAndHandler } from "../../Display";

export default function Running({
  dispInfo,
  availableActions,
  runAction,
}: OpInfoAndHandler<"running">) {
  const isSegment = dispInfo.timelineElement.type === "segment";
  const isLastElement = dispInfo.nextTimelineElement === null;

  return (
    <>
      <div className="current-element">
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
            <li key={task.id}>{task.title}</li>
          ))}
        </ul>
      </div>
    </>
  );
}

function Segment() {}
function Buffer() {}
