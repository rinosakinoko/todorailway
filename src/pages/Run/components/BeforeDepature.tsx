import { OpInfoAndHandler } from "..";

export default function BeforeDepiature({
  dispInfo,
  availableActions,
  runAction,
}: OpInfoAndHandler<"beforeDepature">) {
  return (
    <section className="after-departure-section min-h-full flex flex-col gap-20 p-10 items-center justify-center">
      <div className="before-main glass p-8">
        <table>
          <thead>
            <tr>
              <th></th>
              <th>種別</th>
              <th>列車名</th>
              <th>開始</th>
              <th>終了</th>
            </tr>
          </thead>
          <tbody>
            <tr>
              <td>先発</td>
              <td>{dispInfo.nextTrainPath.trainType}</td>
              <td>{dispInfo.nextTrainPath.name}</td>
              <td>{dispInfo.nextTrainPath.startTime}</td>
              <td>{dispInfo.nextTrainPath.endTime}</td>
            </tr>
          </tbody>
        </table>
        <h2>出発前</h2>
        <p>
          先発: [{dispInfo.nextTrainPath.trainType}]{" "}
          {dispInfo.nextTrainPath.name}
        </p>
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
    </section>
  );
}
