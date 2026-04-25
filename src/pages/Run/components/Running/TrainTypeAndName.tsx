import { TrainType } from "../../../../bindings/type";

export default function TrainTypeAndName(trainType: TrainType, name: string) {
  return (
    <span className="flex flex-row gap-4 text-center items-center">
      {generateTrainTypeSpan(trainType)}
      <span className="inline-block text-3xl font-medium">{name}</span>
    </span>
  );
}

function generateTrainTypeSpan(trainType: TrainType) {
  // 将来的にはi18nなどに対応させたい。
  // あとUserPreferencesで種別名や表示色をカスタマイズできるようにするのも面白そう。
  let displayTrainType: string;
  let letterSpacing: string = "tracking-[1.5rem] indent-[1.5rem]";
  let className: string;
  switch (trainType) {
    case "local":
      displayTrainType = "普通";
      className = "bg-linear-to-br from-[#8a8a8a] to-[#000000]";
      break;
    case "semiExpress":
      displayTrainType = "準急";
      className = "bg-linear-to-br from-[#90ffad] to-[#45BA64]";
      break;
    case "express":
      displayTrainType = "急行";
      className = "bg-linear-to-br from-[#ffd0a7] to-[#ff8921]";
      break;
    case "rapidExpress":
      displayTrainType = "快速急行";
      className = "bg-linear-to-br from-[#74d5ff] to-[#0178ff]";
      letterSpacing = "tracking-[0rem] indent-[0rem]";
      break;
    case "limitedExpress":
      displayTrainType = "特急";
      className = "bg-linear-to-br from-[#ff93a2] to-[#ff0000]";

      break;
    case "extra":
      displayTrainType = "臨時";
      className = "bg-linear-to-br from-[#8a8a8a] to-[#000000]";
      break;
    default:
      displayTrainType = trainType;
      className = "bg-linear-to-br from-[#8a8a8a] to-[#000000]";
  }

  return (
    <span
      className={`inline-block flex-none  align-middle text-4xl font-bold rounded-xl text-white  text-center  [text-align-last:center] w-44 px-2 pb-3 pt-2 ${className} ${letterSpacing}`}
    >
      {displayTrainType}
    </span>
  );
}
