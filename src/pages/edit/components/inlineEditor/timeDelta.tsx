import { t } from "i18next";
import { useState } from "react";
import { hourToMin, minToSec, secToHourMin } from "../../../../utils/time";
import { debugPrinter } from "../../../../devtools/debugPrinter";

export function InlineTimeDeltaEditor({
  defaultValueSec,
  onConfirm,
  inputBoxStyles,
  displaySpanStyles,
  isError,
}: {
  defaultValueSec: number;
  onConfirm: (timeDeltaSec: number) => void;
  inputBoxStyles?: string;
  displaySpanStyles?: string;
  isError?: boolean;
}) {
  // 1. テキストの内容を管理するState
  const { hour: defaultHour, min: defaultMin } = secToHourMin(defaultValueSec);

  const [hour, setHour] = useState(defaultHour);
  const [minute, setMinute] = useState(defaultMin);

  // 2. 編集モード（true）と通常モード（false）を切り替えるState
  const [isHourEditing, setIsHourEditing] = useState(false);
  const [isMinuteEditing, setIsMinuteEditing] = useState(false);

  // Enterキーが押された時の処理
  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter" && !e.nativeEvent.isComposing) {
      // フォーカスを外す（これによりonBlurイベントが発火します）
      e.currentTarget.blur();
    }
  };

  // フォーカスが外れた（確定した）時の処理
  const handleHour = (newHour: number) => {
    setIsHourEditing(false); // 通常モードに戻す
    onConfirm?.(minToSec(hourToMin(newHour) + minute));
  };
  const handleMin = (newMin: number) => {
    setIsMinuteEditing(false); // 通常モードに戻す
    onConfirm?.(minToSec(hourToMin(hour) + newMin));
  };

  return (
    <div
      className={`flex flex-row items-center gap-1 ${isError ? "rounded-2xs rounded-md border-2 border-red-600/50 p-1 shadow-md shadow-red-600/30" : ""}`}
    >
      {isHourEditing ? (
        <>
          <input
            type="number"
            className={inputBoxStyles}
            onKeyDown={handleKeyDown}
            value={hour}
            onChange={(e) => setHour(Number(e.currentTarget.value))}
            min={0}
            max={23}
            step={1}
            autoFocus
            onBlur={(e) => {
              const newHour = Number(e.currentTarget.value);
              if (!isNaN(newHour)) {
                handleHour(newHour);
              }
            }}
          />
          <span>{t("hours")}</span>
        </>
      ) : (
        // ─── 通常モード（通常のテキスト要素を表示） ───
        <span
          onClick={() => setIsHourEditing(true)} // クリックで編集モードへ
          className={displaySpanStyles}
        >
          {hour || 0} {t("hours")}
        </span>
      )}
      {isMinuteEditing ? (
        <>
          <input
            type="number"
            className={inputBoxStyles}
            onKeyDown={handleKeyDown}
            value={minute}
            onChange={(e) => setMinute(Number(e.currentTarget.value))}
            min={0}
            max={59}
            step={1}
            autoFocus
            onBlur={(e) => {
              const newMinute = Number(e.currentTarget.value);
              if (!isNaN(newMinute)) {
                handleMin(newMinute);
              }
            }}
          />
          <span>{t("minutes")}</span>
        </>
      ) : (
        <>
          <span
            onClick={() => setIsMinuteEditing(true)} // クリックで編集モードへ
            className={displaySpanStyles}
          >
            {minute || 0}
            {t("minutes")}
          </span>
        </>
      )}
    </div>
  );
}
