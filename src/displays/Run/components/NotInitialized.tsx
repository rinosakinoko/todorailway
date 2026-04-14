import { OpInfoAndHandler } from "../Display";

export default function NotInitialized({
  dispInfo,
  availableActions,
  runAction,
}: OpInfoAndHandler<"notInitialized">) {
  return (
    <section className="after-departure-section">
      <header className="run-display-header"></header>
      <div className="run-display-main-section">
        <h2>初期化前</h2>
        <p>レッツ初期化</p>
        <button
          disabled={!availableActions.has("initFromNow")}
          onClick={() => runAction({ kind: "initFromNow", params: {} })}
        >
          Initialize
        </button>
      </div>
    </section>
  );
}
