import { t } from "i18next";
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
