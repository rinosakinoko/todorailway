import { useState } from "react";
import { hourToMin } from "../../../../utils/time";

export function InlineMinutesEditor({
  valueMin,
  onConfirm,
  className,
  id,
}: {
  valueMin: number;
  onConfirm: (_newMin: number) => void;
  className: string;
  id: string;
}) {
  const MIN_MINUTES = 1;
  const MAX_MINUTES = hourToMin(24);

  const [minute, setMinute] = useState(valueMin);

  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter" && !e.nativeEvent.isComposing) {
      e.currentTarget.blur();
    }
  };

  const handleConfirm = (newMinTxt: string) => {
    const newMin = Number(newMinTxt);

    onConfirm(newMin);
  };

  return (
    <input
      id={id}
      type="number"
      onKeyDown={handleKeyDown}
      value={minute}
      onChange={(e) => setMinute(Number(e.currentTarget.value))}
      min={MIN_MINUTES}
      max={MAX_MINUTES}
      step={1}
      onBlur={(e) => {
        handleConfirm(e.currentTarget.value);
      }}
      className={className}
    />
  );
}
