import { AvailableCommands, FinishedView } from "..";
import { DispatchMutation } from "../../../logic/useToDoRailway";
import { hasKind } from "../../../utils/commands";
import { nowISOString } from "../../../utils/nowISOString";

export default function Finished({
  view,
  availableCommands,
  mutation,
}: {
  view: FinishedView;
  availableCommands: AvailableCommands;
  mutation: DispatchMutation;
}) {
  return (
    <section className="after-departure-section">
      <header className="run-display-header">
        <button
          disabled={!hasKind(availableCommands, "terminate")}
          onClick={() =>
            mutation.mutate({ kind: "terminate", now: nowISOString() })
          }
        >
          終了する
        </button>
      </header>
      <div className="run-display-main-section">
        <h2>ふぃにっしゅ</h2>
        <p>おつかれさん</p>
        <p>{view.status}</p>
        <button
          disabled={!hasKind(availableCommands, "terminate")}
          onClick={() =>
            mutation.mutate({ kind: "terminate", now: nowISOString() })
          }
        >
          終了する
        </button>
      </div>
    </section>
  );
}
