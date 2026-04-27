import { OpInfoAndHandler } from "..";
import { TrainType } from "../../../bindings/type";
import {
  convertTrainTypeForDisplay,
  deriveTrainTypeColor,
} from "../../../utils/trainTypes";

export default function BeforeDepiature({
  dispInfo,
  availableActions,
  runAction,
}: OpInfoAndHandler<"beforeDepature">) {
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
    <section className="after-departure-section min-h-full flex flex-col gap-20 p-10 items-center justify-center">
      <div className="before-main glass flex flex-col gap-4 p-8">
        <div className="table-round-frame rounded-xl overflow-hidden ">
          <table className="">
            <thead className="text-center ">
              <tr className="bg-white/50 [&>th]:p-0.5">
                <th className=""></th>
                <th>種別</th>
                <th>列車名</th>
                <th>開始時刻</th>
                <th className="">遅延</th>
              </tr>
            </thead>
            <tbody className="text-center ">
              {[dispInfo.nextTrainPath, ...dispInfo.followingTrainPaths].map(
                (trainPath, index) => (
                  <tr
                    key={trainPath.id}
                    className="even:bg-white/60 odd:bg-white/40  border-collapse [&>td]:p-2 first:[&>td:first-child]:font-bold"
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
                    <td>{trainPath.plannedStart}</td>
                    <td>{calcDelay(trainPath.plannedStart)}</td>
                  </tr>
                ),
              )}
            </tbody>
          </table>
        </div>

        <div className="buttons flex flex-row gap-4 justify-center">
          <button
            disabled={!availableActions.has("start")}
            onClick={() => runAction({ kind: "start", params: {} })}
          >
            出発！
          </button>
          <button
            disabled={!availableActions.has("kill")}
            onClick={() => runAction({ kind: "kill", params: {} })}
          >
            kill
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
      className={`inline-block flex-none  align-middle text-xl font-bold rounded-sm text-white  text-justify  [text-align-last:justify] w-28 px-4
         pb-1 pt-0.5 ${colorClass}`}
    >
      {trainTypeForDisplay}
    </span>
  );
}
