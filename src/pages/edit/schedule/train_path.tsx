import { TrainPathEditView } from ".";
import { ScheduleEditView } from "..";
import { EditMutation } from "../../../backend/useToDoRailway";

export default function TrainPath({
  view
  mutation,
}: {
  view: TrainPathEditView;
  mutation: EditMutation;
}) {
  return (
    <>
      <div>
        <div>
          <h1>編集中：{view.name}</h1>
          {warnings.includes({ kind: "notNamed" }) && (
            <p>名前が設定されていません</p>
          )}
          <input
            type="text"
            onBlur={(e) => {
              mutation.mutate({
                kind: "schedule",
                detail: { kind: "setName", name: e.target.value },
              });
            }}
          />
        </div>
        <div>
          <p>{view.startTime}</p>
        </div>
        <button
          onClick={() => {
            mutation.mutate({ kind: "close" });
          }}
        >
          やめた
        </button>
        <button
          disabled={!(warnings.length === 0)}
          onClick={() => {
            mutation.mutate({ kind: "finalize" });
          }}
          onMouseOver={(e) => {
            e.currentTarget.title = "警告を消してね";
          }}
        >
          確定申告
        </button>
      </div>
    </>
  );
}
