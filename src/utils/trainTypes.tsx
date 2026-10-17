import { t } from "i18next";
import { TrainType } from "../bindings/type";
import { minToSec } from "./time";

export const deriveTrainTypeColor = (trainType: TrainType) => {
  let className: string;
  switch (trainType) {
    case "local":
      className = "bg-blue-900 ";
      return className;
    case "semiExpress":
      className = "bg-green-700";
      return className;
    case "express":
      className = "bg-yellow-600";
      return className;
    case "rapidExpress":
      className = "bg-cyan-600";
      return className;
    case "limitedExpress":
      className = "bg-red-800";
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
  const displayName = mapTrainTypeToString(trainType);
  return (
    <span className="flex flex-row items-center justify-around">
      {Array.from(displayName).map((char, index) => (
        <span key={index}>{char}</span>
      ))}
    </span>
  );
};

export const mapTrainTypeToString = (trainType: TrainType) => {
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
  value,
  className,
  OptionStyles,
  id,
}: {
  onChange?: (trainType: TrainType) => void;
  exclude?: TrainType[];
  value?: TrainType;
  className?: string;
  OptionStyles?: string;
  id?: string;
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
        id={id}
        className={className}
        onChange={(e) => {
          onChange?.(e.currentTarget.value as TrainType);
        }}
        value={value}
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
      {mapTrainTypeToString(trainType)}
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
