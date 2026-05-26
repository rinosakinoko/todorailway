import { TrainType } from "../bindings/type";

export const deriveTrainTypeColor = (trainType: TrainType) => {
  let className: string;
  switch (trainType) {
    case "local":
      className = "bg-linear-to-br from-gray-500 to-black";
      return className;
    case "semiExpress":
      className = "bg-linear-to-br from-green-400 to-green-700";
      return className;
    case "express":
      className = "bg-linear-to-br from-orange-300 to-orange-600";
      return className;
    case "rapidExpress":
      className = "bg-linear-to-br from-cyan-300 to-blue-600";
      return className;
    case "limitedExpress":
      className = "bg-linear-to-br from-red-300 to-red-600";
      return className;
    case "extra":
      className = "bg-linear-to-br from-gray-500 to-black";
      return className;
    default:
      className = "bg-linear-to-br from-gray-500 to-black";
      return className;
  }
};

export const convertTrainTypeForDisplay = (trainType: TrainType) => {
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
};
