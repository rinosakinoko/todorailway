import { t } from "i18next";
import { AvailableCommands, BeforeDepartureView } from "..";
import { DispatchMutation } from "../../../backend/useToDoRailway";
import {
  nowISOString,
  splitLocalDateTime,
  to2DigitString,
  toLocalDateTimeString,
  useNow,
  utcStringIntoLocalObj,
} from "../../../utils/time";
import {
  adjustedTrainTypeForDisplay,
  deriveTrainTypeColor,
} from "../../../utils/trainTypes";

import { UtcString } from "../../../bindings/contracts";

export default function BeforeDeparture({
  view,

  mutation,
}: {
  view: BeforeDepartureView;
  availableCommands: AvailableCommands;
  mutation: DispatchMutation;
}) {
  const now = useNow();
  const calcDelay = (plannedStartISOString: string) => {
    const plannedStart = new Date(plannedStartISOString);
    const delay = Math.floor((now.getTime() - plannedStart.getTime()) / 60000);
    return delay > 0 ? `${t("dispatch.delay")} ${delay}${t("minutes")}` : "";
  };

  /*
  学習メモ：tableタグどものスタイリング
  table,thead,tbnody,trはcssでスタイリングするのがむずい。背景色とかなら行けるけど、margin,paddingあたりのスペースの調整がむずい。
  なので、tableをdivで囲って角丸にしてはみ出し削除で対応したりと工夫が必要。
  
  */
  return (
    <section className="flex h-screen max-h-screen min-h-screen flex-col items-center justify-center gap-8 px-8 py-8">
      <article className="flex h-full max-h-10/12 max-w-300 flex-col items-center gap-2 overflow-y-auto rounded-md border-4 border-mist-800">
        <div className="flex w-full flex-row items-center gap-4 bg-mist-800 p-4">
          <p className="aspect-square h-10 rounded-md bg-mist-200 text-center align-middle text-4xl font-bold text-mist-800">
            {view.followingTrainPaths.length + 1}
          </p>
          <p className="flex h-10 items-center justify-center rounded-md bg-black px-4 py-2 text-2xl font-bold">
            <span>
              {
                splitLocalDateTime(
                  toLocalDateTimeString(now.toString() as UtcString),
                )[1]
              }
            </span>
          </p>
          <h2 className="lineclamp-1 max-w-full text-2xl font-bold text-ellipsis whitespace-nowrap">
            {view.schedule.name}
          </h2>
        </div>

        <div className="px-4">
          {/*学習メモ：列幅を指定したいなら、tableタグにtable-fixedが必須。でないと自動で伸縮してしまう...*/}
          <table className="h-full w-full table-fixed border-collapse text-xl">
            {/* 学習メモ：colgroupは、縦の列をグループ化して制御するための要素 */}
            <colgroup>
              <col className="w-1/12" />
              <col className="w-1/12 min-w-16" />
              <col className="w-2/12" />
              <col className="w-6/12" />
              <col className="w-2/12" />
            </colgroup>
            <tbody className="[&>tr]:first:animate-pulse">
              {[view.nextTrainPath, ...view.followingTrainPaths].map(
                (path, idx) => (
                  // [&>td]は、現在の要素(&)の直下(>)のtd要素を指定

                  <tr
                    className="border-mist-700 text-left not-last:border-b [&>td]:py-4 [&>td]:text-left"
                    key={path.id}
                  >
                    <td className="hidden w-full items-center justify-start text-base md:inline-flex">
                      {(() => {
                        switch (idx) {
                          case 0:
                            return t("dispatch.depatureOrder.1st");
                          case 1:
                            return t("dispatch.depatureOrder.2nd");
                          case 2:
                            return t("dispatch.depatureOrder.3rd");
                          default:
                            return t("dispatch.depatureOrder.nth", {
                              order: idx + 1,
                            });
                        }
                      })()}
                    </td>
                    <td className="text-xl font-bold">
                      {utcStringIntoLocalObj(path.start).hour}:
                      {to2DigitString(utcStringIntoLocalObj(path.start).minute)}
                    </td>
                    <td className="inline-flex w-full items-center justify-center">
                      <span
                        className={`inline-block w-full max-w-22 rounded-sm p-0.5 text-xl font-bold ${deriveTrainTypeColor(path.trainType)}`}
                      >
                        {adjustedTrainTypeForDisplay(path.trainType)}
                      </span>
                    </td>
                    <td className="overflow-hidden font-bold text-ellipsis whitespace-nowrap">
                      {path.name}
                    </td>
                    <td className="font-bold text-red-500">
                      {calcDelay(path.start)}
                    </td>
                  </tr>
                ),
              )}
            </tbody>
          </table>
        </div>
      </article>

      <nav className="flex w-full max-w-300 flex-row justify-center gap-4">
        <button
          onClick={() =>
            mutation.mutate({ kind: "progress", now: nowISOString() })
          }
          className="rounded-md bg-sky-600/80 px-8 py-2 text-2xl font-bold transition-all hover:scale-105 hover:bg-sky-600/90 active:scale-95"
        >
          {t("dispatch.start")}
        </button>
      </nav>
    </section>
  );
}
