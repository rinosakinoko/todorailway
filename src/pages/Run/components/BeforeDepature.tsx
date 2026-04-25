import { OpInfoAndHandler } from "..";

export default function BeforeDepiature({
  dispInfo,
  availableActions,
  runAction,
}: OpInfoAndHandler<"beforeDepature">) {
  return (
    <section className="after-departure-section">
      <header className="run-display-header">
        <button
          disabled={!availableActions.has("kill")}
          onClick={() => runAction({ kind: "kill", params: {} })}
        >
          kill
        </button>
      </header>
      <div className="run-display-main-section">
        <h2>出発前</h2>
        <p>
          先発: [{dispInfo.nextTrainPath.trainType}]{" "}
          {dispInfo.nextTrainPath.name}
        </p>
        <button
          disabled={!availableActions.has("start")}
          onClick={() => runAction({ kind: "start", params: {} })}
        >
          Start
        </button>
      </div>
    </section>
  );
}
