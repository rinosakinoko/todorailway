import { ScheduleEditView } from "..";
import { EditMutation } from "../../../backend/useToDoRailway";
import {
  DraftScheduleWarning,
  DraftTrainPathWarning,
  ScheduleEditCommandForm,
  TaskEditCommandForm,
  TrainPathEditCommandForm,
} from "../../../bindings/contracts";
import {
  ISOLocalDateTime,
  toLocalDateTime,
  withTimeZone,
} from "../../../utils/time";
import TrainPathOrTimeSpace from "./train_path";

export default function Schedule({
  view: { view, available_commands, warnings },
  mutation,
}: {
  view: ScheduleEditView;
  mutation: EditMutation;
}) {
  let mutateSchedule: ScheduleMutation = (command: ScheduleEditCommandForm) => {
    mutation.mutate({ kind: "schedule", detail: command });
  };

  return (
    <>
      <div>
        <div>
          <h1>編集中：{view.name}</h1>
          {warningsIncludes(warnings, "notNamed") && (
            <p>名前が設定されていません</p>
          )}
          <input
            type="text"
            onBlur={(e) => {
              mutateSchedule({ kind: "setName", name: e.currentTarget.value });
            }}
          />
        </div>
        <div>
          <p>{toLocalDateTime(view.startTime)}</p>
          {warningsIncludes(warnings, "withoutStartTime") && (
            <p>開始時間が設定されていません</p>
          )}
          <input
            type="datetime-local"
            onChange={(e) => {
              mutateSchedule({
                kind: "setStartTime",
                start_time: withTimeZone(
                  e.currentTarget.value as ISOLocalDateTime,
                ),
              });
            }}
          />
        </div>
        <div>
          {view.trainPaths.map((trainPath, index) => {
            let mutateTrainPath: TrainPathOrSpaceTimeMutation = (
              command: TrainPathEditCommandForm,
            ) => {
              mutateSchedule({ kind: "editTrainPath", index, command });
            };
            return (
              <>
                <button
                  onClick={() => {
                    mutateSchedule({ kind: "insertTrainPath", index });
                  }}
                >
                  トレインパスを追加
                </button>
                <hr />
                <button
                  onClick={() => {
                    mutateSchedule({ kind: "removeFromTrainPaths", index });
                  }}
                >
                  削除
                </button>
                <TrainPathOrTimeSpace
                  key={
                    trainPath.kind === "trainPath"
                      ? trainPath.view.trainPathId
                      : index
                  }
                  view={trainPath}
                  mutate={mutateTrainPath}
                  warnings={extractTrainPathsWarnings(index, warnings)}
                />

                <hr />
              </>
            );
          })}
          <button
            onClick={() => {
              mutateSchedule({ kind: "pushTrainPath" });
            }}
          >
            トレインパスを追加
          </button>
        </div>
        {/* <div>
          {  let mutateTask: TaskMutation = (
    index: number,
    command: TaskEditCommandForm,
  ) => {
    mutateSchedule({ kind: "editTask", index, command });
  };
}
        </div> */}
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

export type TrainPathOrSpaceTimeEditView =
  ScheduleEditView["view"]["trainPaths"][number];
export type TaskEditView = ScheduleEditView["view"]["tasks"][number];
export type ScheduleMutation = (command: ScheduleEditCommandForm) => void;
export type TrainPathOrSpaceTimeMutation = (
  command: TrainPathEditCommandForm,
) => void;
export type TaskMutation = (command: TaskEditCommandForm) => void;
function extractTrainPathsWarnings(
  index: number,
  warnings: DraftScheduleWarning[],
): DraftTrainPathWarning[] {
  return warnings
    .filter((w) => w.kind === "trainPath")
    .filter((w) => w.index === index)
    .flatMap((w) => w.details);
}

export function warningsIncludes<W extends { kind: string }>(
  warnings: W[],
  kind: W["kind"],
): boolean {
  return warnings.some((w) => w.kind === kind);
}
