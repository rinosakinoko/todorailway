import { t } from "i18next";
import { TrainType } from "../bindings/type";
import { minToSec } from "./time";

export const deriveTrainTypeColor = (trainType: TrainType) => {
  let className: string;
  switch (trainType) {
    case "local":
      className = "bg-gray-500/50 border border-gray-300";
      return className;
    case "semiExpress":
      className = "bg-green-500/50 border border-green-300";
      return className;
    case "express":
      className = "bg-yellow-500/50 border border-yellow-300";
      return className;
    case "rapidExpress":
      className = "bg-sky-500/50 border border-sky-300";
      return className;
    case "limitedExpress":
      className = "bg-red-600/50 border border-red-300";
      return className;
    case "extra":
      className = "bg-gray-500/50 border border-gray-300";
      return className;
    default:
      className = "bg-gray-500/50 border border-gray-300";
      return className;
  }
};

export const adjustedTrainTypeForDisplay = (trainType: TrainType) => {
  const displayName = convertTrainTypeForDisplay(trainType);
  return (
    <span className="flex flex-row items-center justify-around">
      {Array.from(displayName).map((char, index) => (
        <span key={index}>{char}</span>
      ))}
    </span>
  );
};

export const convertTrainTypeForDisplay = (trainType: TrainType) => {
  switch (trainType) {
    case "local":
      return t("trainType.local");
    case "semiExpress":
      return t("trainType.semiExpress");
    case "express":
      return t("trainType.express");
    case "rapidExpress":
      return t("trainType.rapidExpress");
    case "limitedExpress":
      return t("trainType.limitedExpress");
    case "extra":
      return t("trainType.extra");
  }
};

export function TrainTypeSelect({
  onChange,
  exclude,
  defaultValue,
  className,
  OptionStyles,
}: {
  onChange?: (trainType: TrainType) => void;
  exclude?: TrainType[];
  defaultValue?: TrainType;
  className?: string;
  OptionStyles?: string;
}) {
  let types: TrainType[] = [
    "local",
    "semiExpress",
    "express",
    "rapidExpress",
    "limitedExpress",
    "extra",
  ];
  if (exclude) {
    types = types.filter((t) => !exclude.includes(t));
  }
  return (
    <>
      <select
        className={className}
        onChange={(e) => {
          onChange?.(e.currentTarget.value as TrainType);
        }}
        value={defaultValue}
      >
        {types.map((t) => (
          <TrainTypeOption key={t} trainType={t} OptionStyles={OptionStyles} />
        ))}
      </select>
    </>
  );
}
function TrainTypeOption({
  trainType,
  OptionStyles,
}: {
  trainType: TrainType;
  OptionStyles?: string;
}) {
  return (
    <option className={OptionStyles} value={trainType}>
      {convertTrainTypeForDisplay(trainType)}
    </option>
  );
}
export function deriveSegmentAndBufferDurationSecFromTrainType(
  trainType: TrainType,
) {
  switch (trainType) {
    case "local":
      return {
        segment: minToSec(10),
        buffer: minToSec(5),
      };
    case "semiExpress":
      return {
        segment: minToSec(20),
        buffer: minToSec(5),
      };
    case "express":
      return {
        segment: minToSec(25),
        buffer: minToSec(5),
      };
    case "rapidExpress":
      return {
        segment: minToSec(50),
        buffer: minToSec(5),
      };
    case "limitedExpress":
      return {
        segment: minToSec(75),
        buffer: minToSec(5),
      };
    default:
      return {
        segment: minToSec(25),
        buffer: minToSec(5),
      };
  }
}
