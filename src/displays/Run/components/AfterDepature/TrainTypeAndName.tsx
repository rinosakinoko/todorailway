import { TrainType } from "../../../../bindings/type";

export default function TrainTypeAndName(trainType: TrainType, name: string) {
  return (
    <h1>
      {generateTrainTypeSpan(trainType)} {name}
    </h1>
  );
}

function generateTrainTypeSpan(trainType: TrainType) {
  // 将来的にはi18nなどに対応させたい。
  let displayTrainType: string;
  let colorCode: string;
  switch (trainType) {
    case "local":
      displayTrainType = "普通";
      break;
    case "semiExpress":
      displayTrainType = "準急";
      break;
    case "express":
      displayTrainType = "急行";
      break;
    case "rapidExpress":
      displayTrainType = "快速急行";
      break;
    case "limitedExpress":
      displayTrainType = "特急";
      break;
    case "extra":
      displayTrainType = "臨時";
      break;
    default:
      displayTrainType = trainType;
  }

  return <span className="bg-red-600 text-white">{displayTrainType}</span>;
}
