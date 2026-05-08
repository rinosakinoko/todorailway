import { OpInfoAndHandler } from "..";

export default function Finished({
  availableActions,
  runAction,
}: OpInfoAndHandler<"finished">) {
  return (
    <section className="after-departure-section">
      <header className="run-display-header">
        <button
          disabled={!availableActions.has("terminate")}
          onClick={() => runAction({ kind: "terminate", params: {} })}
        ></button>
      </header>
      <div className="run-display-main-section">
        <h2>ふぃにっしゅ</h2>
        <p>おつかれさん</p>
        <button
          disabled={!availableActions.has("terminate")}
          onClick={() => runAction({ kind: "terminate", params: {} })}
        >
          終了する
        </button>
      </div>
    </section>
  );
}
