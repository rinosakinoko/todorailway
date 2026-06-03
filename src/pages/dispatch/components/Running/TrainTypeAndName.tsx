import { TrainType } from "../../../../bindings/type";
import {
  convertTrainTypeForDisplay,
  deriveTrainTypeColor,
} from "../../../../utils/trainTypes";

export default function TrainTypeAndName(trainType: TrainType, name: string) {
  return (
    <span className="flex flex-row gap-4 text-center items-center">
      {generateTrainTypeSpan(trainType)}
      <span className="inline-block text-3xl font-medium">{name}</span>
    </span>
  );
}

function generateTrainTypeSpan(trainType: TrainType) {
  const trainTypeForDisplay = convertTrainTypeForDisplay(trainType);
  const colorClass = deriveTrainTypeColor(trainType);
  const letterSpacing =
    trainTypeForDisplay == "快速急行"
      ? "tracking-[0rem] indent-[0rem]"
      : "tracking-[1.5rem] indent-[1.5rem]";
  return (
    <span
      className={`inline-block flex-none  align-middle text-4xl font-bold rounded-xl text-white  text-center  [text-align-last:center] w-44 px-2 pb-3 pt-2 ${colorClass} ${letterSpacing}`}
    >
      {trainTypeForDisplay}
    </span>
  );
}
