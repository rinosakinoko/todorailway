import { OpInfoAndHandler } from "../Display";

export default function Finished({
  dispInfo,
  availableActions,
  runAction,
}: OpInfoAndHandler<"finished">) {
  return (
    <section className="after-departure-section">
      <header className="run-display-header">
        <button
          disabled={!availableActions.has("kill")}
          onClick={() => runAction({ kind: "kill", params: {} })}
        ></button>
      </header>
      <div className="run-display-main-section">
        <h2>ふぃにっしゅ</h2>
        <p>おつかれさん</p>
        <button
          disabled={!availableActions.has("kill")}
          onClick={() => runAction({ kind: "kill", params: {} })}
        >
          終了する
        </button>
      </div>
    </section>
  );
}
