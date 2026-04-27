import { TrainType } from "../bindings/type";

export function deriveTrainTypeColor(trainType: TrainType) {
  let className: string;
  switch (trainType) {
    case "local":
      className = "bg-linear-to-br from-[#8a8a8a] to-[#000000]";
      return className;
    case "semiExpress":
      className = "bg-linear-to-br from-[#90ffad] to-[#45BA64]";
      return className;
    case "express":
      className = "bg-linear-to-br from-[#ffd0a7] to-[#ff8921]";
      return className;
    case "rapidExpress":
      className = "bg-linear-to-br from-[#74d5ff] to-[#0178ff] ";
      return className;
    case "limitedExpress":
      className = "bg-linear-to-br from-[#ff93a2] to-[#ff0000]";
      return className;
    case "extra":
      className = "bg-linear-to-br from-[#8a8a8a] to-[#000000]";
      return className;
    default:
      className = "bg-linear-to-br from-[#8a8a8a] to-[#000000]";
      return className;
  }
}

export function convertTrainTypeForDisplay(trainType: TrainType) {
  switch (trainType) {
    case "local":
      return "普通";
    case "semiExpress":
      return "準急";
    case "express":
      return "急行";
    case "rapidExpress":
      return "快速急行";
    case "limitedExpress":
      return "特急";
    case "extra":
      return "臨時";
    default:
      return trainType;
  }
}
