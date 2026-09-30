import { useState } from "react";

import {
  adjustedTrainTypeForDisplay,
  convertTrainTypeForDisplay,
  deriveTrainTypeColor,
} from "../../../../utils/trainTypes";
import { TrainType } from "../../../../bindings/type";

export function InlineTrainTypeEditor({
  onConfirm,
  exclude,
  defaultTrainType,
  selectStyles,
  OptionStyles,
  isError,
}: {
  onConfirm: (trainType: TrainType) => void;
  exclude?: TrainType[];
  defaultTrainType?: TrainType;
  selectStyles?: string;
  OptionStyles?: string;
  isError?: boolean;
}) {
  const [isEditing, setIsEditing] = useState(false);
  const [trainType, setTrainType] = useState<TrainType>(
    defaultTrainType || "local",
  );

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

  const handleChange = (newTrainType: TrainType) => {
    setTrainType(newTrainType);
    onConfirm?.(newTrainType);
    setIsEditing(false); // 通常モードに戻す
  };

  const trainTypeStyles = `${deriveTrainTypeColor(trainType)} inline-block w-20 flex-none rounded-sm px-1 pt-0.5 pb-1 align-middle  font-bold text-white [text-justify:inter-character] [text-align-last:justify]
`;
  return (
    <>
      {isEditing ? (
        <select
          className={` ${trainTypeStyles} ${selectStyles}`}
          onChange={(e) => {
            handleChange(e.currentTarget.value as TrainType);
          }}
          onBlur={(e) => {
            handleChange(e.currentTarget.value as TrainType);
          }}
          onFocus={(e) => e.currentTarget.showPicker()}
          value={trainType}
          autoFocus
        >
          {types.map((t, i) => (
            <option
              key={`${t}-${i}`}
              className={`text-black ${OptionStyles}`}
              value={t}
            >
              {convertTrainTypeForDisplay(t)}
            </option>
          ))}
        </select>
      ) : (
        <span
          onClick={() => setIsEditing(true)}
          className={`${trainTypeStyles} ${isError ? "rounded-2xs rounded-md border-2 border-red-600/50 p-1 shadow-md shadow-red-600/30" : ""}`}
        >
          {adjustedTrainTypeForDisplay(trainType)}
        </span>
      )}
    </>
  );
}
