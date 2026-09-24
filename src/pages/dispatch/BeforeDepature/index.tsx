import { t } from "i18next";
import { AvailableCommands, BeforeDepartureView } from "..";
import { DispatchMutation } from "../../../backend/useToDoRailway";
import {
  nowISOString,
  to2DigitString,
  utcStringIntoLocalObj,
} from "../../../utils/time";
import {
  adjustedTrainTypeForDisplay,
  deriveTrainTypeColor,
} from "../../../utils/trainTypes";
import { FrameButton } from "../../../components/Button";

export default function BeforeDeparture({
  view,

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
    return delay > 0 ? `+${delay}${t("minutes")}` : "";
  };

  /*
  学習メモ：tableタグどものスタイリング
  table,thead,tbnody,trはcssでスタイリングするのがむずい。背景色とかなら行けるけど、margin,paddingあたりのスペースの調整がむずい。
  なので、tableをdivで囲って角丸にしてはみ出し削除で対応したりと工夫が必要。
  
  */
  return (
    <section className="before-departure-section flex h-screen p-5">
      <div className="before-main flex w-full flex-col gap-4 p-3">
        <article className="flex flex-col items-center gap-2 rounded-lg border-2 border-gray-600 p-3">
          <table className="w-full text-center">
            <thead>
              <tr className="p-0.5">
                <th className="hidden md:block"></th>
                <th>{t("dispatch.startTime")}</th>
                <th>{t("trainType.title")}</th>
                <th>{t("name")}</th>
                <th>{t("dispatch.delay")}</th>
              </tr>
            </thead>
            <tbody className="[&>tr]:hover:bg-gray-100/10">
              {[view.nextTrainPath, ...view.followingTrainPaths].map(
                (path, idx) => (
                  // [&>td]は、現在の要素(&)の直下(>)のtd要素を指定

                  <tr
                    className="border-t border-gray-600 [&>td]:p-1"
                    key={path.id}
                  >
                    <td className="hidden md:block">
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
                    <td>
                      {utcStringIntoLocalObj(path.start).hour}:
                      {to2DigitString(utcStringIntoLocalObj(path.start).minute)}
                    </td>
                    <td>
                      <span
                        className={`inline-block min-w-16 rounded-sm p-0.5 text-sm font-bold ${deriveTrainTypeColor(path.trainType)}`}
                      >
                        {adjustedTrainTypeForDisplay(path.trainType)}
                      </span>
                    </td>
                    <td>{path.name}</td>
                    <td className="text-red-500">{calcDelay(path.start)}</td>
                  </tr>
                ),
              )}
            </tbody>
          </table>
        </article>

        <nav className="flex flex-row justify-center gap-4">
          <FrameButton
            onClick={() =>
              mutation.mutate({ kind: "progress", now: nowISOString() })
            }
            color="sky"
          >
            {t("dispatch.start")}
          </FrameButton>
          <FrameButton
            onClick={() =>
              mutation.mutate({
                kind: "temporarilyClose",
              })
            }
            color="white"
          >
            {t("dispatch.close")}
          </FrameButton>
        </nav>
      </div>
    </section>
  );
}
