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
              <td>{dispInfo.nextTrainPath.plannedStart}</td>
              <td>{dispInfo.nextTrainPath.plannedEnd}</td>
            </tr>
            {dispInfo.followingTrainPaths.map((trainPath, index) => (
              <tr key={index}>
                <td>
                  {index < 2 ? `次${"々".repeat(index)}発` : `${index}th`}
                </td>
                <td>{trainPath.trainType}</td>
                <td>{trainPath.name}</td>
                <td>{trainPath.plannedStart}</td>
                <td>{trainPath.plannedEnd}</td>
              </tr>
            ))}
          </tbody>
        </table>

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
