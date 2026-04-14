import { TrainType } from "../../../../bindings/type";

export default function TrainTypeAndName(trainType: TrainType, name: string) {
  return (
    <>
      {generateTrainTypeSpan(trainType)} {name}
    </>
  );
}

function generateTrainTypeSpan(trainType: TrainType) {
  // 将来的にはi18nなどに対応させたい。
  // あとUserPreferencesで種別名や表示色をカスタマイズできるようにするのも面白そう。
  let displayTrainType: string;
  let letterSpacing: string = "tracking-[1rem]";
  let bgColor: string;
  switch (trainType) {
    case "local":
      displayTrainType = "普通";
      bgColor = "bg-[#000000]";
      break;
    case "semiExpress":
      displayTrainType = "準急";
      bgColor = "bg-[#45BA64]";
      break;
    case "express":
      displayTrainType = "急行";
      bgColor = "bg-[#FFA04C]";
      break;
    case "rapidExpress":
      displayTrainType = "快速急行";
      bgColor = "bg-[#01B3FF]";
      letterSpacing = "tracking-[0rem]";
      break;
    case "limitedExpress":
      displayTrainType = "特急";
      bgColor = "bg-[#FF4C4C]";
      break;
    case "extra":
      displayTrainType = "臨時";
      bgColor = "bg-[#000000]";
      break;
    default:
      displayTrainType = trainType;
      bgColor = "bg-[#000000]";
  }

  return (
    <span
      className={`text-2xl ${bgColor} rounded-2xl text-white border-2 border-white w-40 h-10 px-2 py-2 ${letterSpacing}`}
    >
      {displayTrainType}
    </span>
  );
}
