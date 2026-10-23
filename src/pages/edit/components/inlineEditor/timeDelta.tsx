import { t } from "i18next";
import { useState } from "react";
import {
  hourToMin,
  minToSec,
  secToHourMinSec,
  secToMin,
} from "../../../../utils/time";

export function InlineTimeDeltaEditor({
  defaultValueSec,
  onConfirm,
  inputBoxStyles,
  displaySpanStyles,
  isError,
}: {
  defaultValueSec: number;
  onConfirm: (_timeDeltaSec: number) => void;
  inputBoxStyles?: string;
  displaySpanStyles?: string;
  isError?: boolean;
}) {
  // 1. テキストの内容を管理するState
  const { hour: defaultHour, min: defaultMin } =
    secToHourMinSec(defaultValueSec);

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

export function InlineTimeDeltaMinutesEditor({
  defaultValueSec,
  onConfirm,
  inputBoxStyles,
  displaySpanStyles,
  isError,
}: {
  defaultValueSec: number;
  onConfirm: (_timeDeltaSec: number) => void;
  inputBoxStyles?: string;
  displaySpanStyles?: string;
  isError?: boolean;
}) {
  // 1. テキストの内容を管理するState
  const defaultMin = secToMin(defaultValueSec);

  const [minute, setMinute] = useState(defaultMin);

  // 2. 編集モード（true）と通常モード（false）を切り替えるState
  const [isEditing, setIsEditing] = useState(false);

  // Enterキーが押された時の処理
  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter" && !e.nativeEvent.isComposing) {
      // フォーカスを外す（これによりonBlurイベントが発火します）
      e.currentTarget.blur();
    }
  };

  // フォーカスが外れた（確定した）時の処理
  const handleMin = (newMin: number) => {
    setIsEditing(false); // 通常モードに戻す
    onConfirm?.(minToSec(newMin));
  };

  return (
    <div
      className={`flex flex-row items-center gap-1 ${isError ? "rounded-2xs rounded-md border-2 border-red-600/50 p-1 shadow-md shadow-red-600/30" : ""}`}
    >
      {isEditing ? (
        <>
          <input
            type="number"
            className={inputBoxStyles}
            onKeyDown={handleKeyDown}
            value={minute}
            onChange={(e) => setMinute(Number(e.currentTarget.value))}
            min={1}
            max={60 * 24}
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
            onClick={() => setIsEditing(true)} // クリックで編集モードへ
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
