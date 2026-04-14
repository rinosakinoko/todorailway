import { OpInfoAndHandler } from "../Display";
import Running from "./AfterDepature/Running";
import Stopping from "./AfterDepature/Stopping";
import TrainTypeAndName from "./AfterDepature/TrainTypeAndName";

export default function AfterDepiature({
  dispInfo,
  availableActions,
  runAction,
}: OpInfoAndHandler<"running" | "stopping">) {
  const trainPath = dispInfo.trainPath;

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
        {(() => {
          if (dispInfo.status === "running") {
            return <Running {...{ dispInfo, availableActions, runAction }} />;
          }
          if (dispInfo.status === "stopping") {
            return <Stopping {...{ dispInfo, availableActions, runAction }} />;
          }
        })()}
      </div>
    </section>
  );
}
