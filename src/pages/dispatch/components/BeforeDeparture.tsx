import { AvailableCommands, BeforeDepartureView } from "..";
import { TrainType } from "../../../bindings/type";
import { DispatchMutation } from "../../../backend/useToDoRailway";
import { hasKind } from "../../../utils/commands";
import { nowISOString } from "../../../utils/nowISOString";
import {
  convertTrainTypeForDisplay,
  deriveTrainTypeColor,
} from "../../../utils/trainTypes";

export default function BeforeDeparture({
  view,
  availableCommands,
  mutation,
}: {
  view: BeforeDepartureView;
  availableCommands: AvailableCommands;
  mutation: DispatchMutation;
}) {
  const calcDelay = (plannedStartISOString: string) => {
    const now = new Date();
    const plannedStart = new Date(plannedStartISOString);
    const delay = Math.floor((now.getTime() - plannedStart.getTime()) / 60000);
    return delay > 0 ? `+${delay}分` : "";
  };

  /*
  学習メモ：tableタグどものスタイリング
  table,thead,tbnody,trはcssでスタイリングするのがむずい。背景色とかなら行けるけど、margin,paddingあたりのスペースの調整がむずい。
  なので、tableをdivで囲って角丸にしてはみ出し削除で対応したりと工夫が必要。
  
  */
  return (
    <section className="after-departure-section flex min-h-full flex-col items-center justify-center gap-20 p-10">
      <div className="before-main glass flex flex-col gap-4 p-8">
        <div className="table-round-frame overflow-hidden rounded-xl">
          <table className="">
            <thead className="text-center">
              <tr className="bg-white/50 [&>th]:p-0.5">
                <th className=""></th>
                <th>種別</th>
                <th>列車名</th>
                <th>開始時刻</th>
                <th className="">遅延</th>
              </tr>
            </thead>
            <tbody className="text-center">
              {[view.nextTrainPath, ...view.followingTrainPaths].map(
                (trainPath, index) => (
                  <tr
                    key={trainPath.id}
                    className="border-collapse odd:bg-white/40 even:bg-white/60 [&>td]:p-2 first:[&>td:first-child]:font-bold"
                  >
                    {/* border-collaspeは隣接するセルの境界線を1本の線に結合して、見た目を整える */}
                    <td>
                      {(() => {
                        switch (index) {
                          case 0:
                            return "先発";
                          case 1:
                            return "次発";
                          case 2:
                            return "次々発";
                          default:
                            return `${index + 1}th`;
                        }
                      })()}
                    </td>
                    <td>
                      <TrainTypeDisplay trainType={trainPath.trainType} />
                    </td>
                    <td>{trainPath.name}</td>
                    <td>{trainPath.start}</td>
                    <td>{calcDelay(trainPath.start)}</td>
                  </tr>
                ),
              )}
            </tbody>
          </table>
        </div>

        <div className="buttons flex flex-row justify-center gap-4">
          <button
            disabled={!hasKind(availableCommands, "start")}
            onClick={() =>
              mutation.mutate({ kind: "start", now: nowISOString() })
            }
          >
            出発！
          </button>
          <button
            disabled={!hasKind(availableCommands, "temporarilyClose")}
            onClick={() =>
              mutation.mutate({
                kind: "temporarilyClose",
              })
            }
          >
            一時停止
          </button>
        </div>
      </div>
    </section>
  );
}

function TrainTypeDisplay({ trainType }: { trainType: TrainType }) {
  const trainTypeForDisplay = convertTrainTypeForDisplay(trainType);
  const colorClass = deriveTrainTypeColor(trainType);
  return (
    <span
      className={`inline-block w-28 flex-none rounded-sm px-4 pt-0.5 pb-1 text-justify align-middle text-xl font-bold text-white [text-align-last:justify] ${colorClass}`}
    >
      {trainTypeForDisplay}
    </span>
  );
}
