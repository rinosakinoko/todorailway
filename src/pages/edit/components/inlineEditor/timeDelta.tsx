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
  const [prevMinute, setPrevMinute] = useState(valueMin);

  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter" && !e.nativeEvent.isComposing) {
      e.currentTarget.blur();
    }
  };

  const handleConfirm = (newMinTxt: string) => {
    const newMin = Number(newMinTxt);

    const isOutOfRange = newMin < MIN_MINUTES || newMin > MAX_MINUTES;
    if (isNaN(newMin) || isOutOfRange) {
      setMinute(prevMinute); // 範囲外の場合は元の値に戻す
      return;
    }

    setPrevMinute(newMin);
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
