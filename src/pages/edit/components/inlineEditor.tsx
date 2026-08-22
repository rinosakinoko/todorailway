import { t } from "i18next";
import { useEffect, useOptimistic, useState } from "react";
import {
  hourToMin,
  ISOLocalDateTime,
  minToSec,
  secToHourMin,
  toLocalDateTime,
  withTimeZone,
} from "../../../utils/time";
import {
  convertTrainTypeForDisplay,
  deriveTrainTypeColor,
} from "../../../utils/trainTypes";
import { TrainType } from "../../../bindings/type";
import { PencilLine } from "lucide-react";

export function InlineTextEditor({
  onConfirm,
  placeholder,
  className,
  defaultValue,
}: {
  onConfirm: (text: string) => void;
  placeholder?: string;
  className?: string;
  defaultValue?: string;
}) {
  //  テキストの内容を管理するState
  const [text, setText] = useState(defaultValue ?? "");
  // defaultValueが変化したら、textもその値に更新する
  // useStateだけだと、defaultValueが変化してもtextは更新されないので、useEffectを使って更新する
  useEffect(() => {
    setText(defaultValue ?? "");
  }, [defaultValue]);

  const [prevText, setPrevText] = useState("");
  //  編集モード（true）と通常モード（false）を切り替えるState
  const [isEditing, setIsEditing] = useState(false);

  const startEditing = () => {
    setPrevText(text);
    setIsEditing(true);
  };

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setText(e.currentTarget.value);
  };

  // Enterキーが押された時の処理
  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter" && !e.nativeEvent.isComposing) {
      // フォーカスを外す（これによりonBlurイベントが発火します）
      e.currentTarget.blur();
    }
  };

  // フォーカスが外れた（確定した）時の処理
  const handleBlur = (_e: React.FocusEvent<HTMLInputElement>) => {
    if (text === "") {
      setText(prevText); // 空文字の場合は元の値に戻す
    } else {
      onConfirm?.(text);
    }
    setIsEditing(false); // 通常モードに戻す
  };

  return (
    <>
      {isEditing ? (
        // ─── 編集モード（テキストボックスを表示） ───
        <input
          type="text"
          value={text}
          onFocus={(e) => e.currentTarget.select()}
          onChange={handleChange}
          onKeyDown={handleKeyDown}
          onBlur={handleBlur}
          className={`${className} border-none outline-none focus:bg-white/50`}
          autoFocus // クリックされた瞬間、自動でテキストボックスにフォーカスを当てる
        />
      ) : (
        // ─── 通常モード（通常のテキスト要素を表示） ───
        <span
          onClick={startEditing}
          className={`${className} flex flex-row items-center gap-1.5`}
        >
          {text || <span className="text-gray-600">{placeholder}</span>}

          <PencilLine className="text-gray-500" size={15} />
        </span>
      )}
    </>
  );
}

export function TextInputWithAction({
  onConfirm,
  placeholder,
  className,
  defaultValue,
}: {
  onConfirm: (text: string) => void;
  placeholder?: string;
  className?: string;
  defaultValue?: string;
}) {
  //  テキストの内容を管理するState
  const [text, setText] = useState(defaultValue || "");

  // Enterキーが押された時の処理
  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter" && !e.nativeEvent.isComposing) {
      // フォーカスを外す（これによりonBlurイベントが発火します）
      e.currentTarget.blur();
    }
  };

  // フォーカスが外れた（確定した）時の処理
  const handleBlur = (e: React.FocusEvent<HTMLInputElement>) => {
    if (e.target.value.trim() !== "") {
      onConfirm?.(text);
    }
    setText(""); // 入力欄を空にする
  };

  return (
    <>
      <input
        type="text"
        value={text}
        onFocus={(e) => e.currentTarget.select()}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={handleKeyDown}
        onBlur={handleBlur}
        className={`${className} w-full border-none outline-none`}
        placeholder={placeholder || ""}
      />
    </>
  );
}

export function InlineTimeDeltaEditor({
  defaultValueSec,
  onConfirm,
  inputBoxStyles,
  displaySpanStyles,
}: {
  defaultValueSec: number;
  onConfirm: (timeDeltaSec: number) => void;
  inputBoxStyles?: string;
  displaySpanStyles?: string;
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
    <>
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
    </>
  );
}

export function InlineTrainTypeEditor({
  onConfirm,
  exclude,
  defaultTrainType,
  selectStyles,
  OptionStyles,
}: {
  onConfirm: (trainType: TrainType) => void;
  exclude?: TrainType[];
  defaultTrainType?: TrainType;
  selectStyles?: string;
  OptionStyles?: string;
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

  const trainTypeStyles = `${deriveTrainTypeColor(trainType)} inline-block w-20 flex-none rounded-sm px-2 pt-0.5 pb-1 align-middle  font-bold text-white [text-justify:inter-character] [text-align-last:justify]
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
          className={`${trainTypeStyles}`}
        >
          {convertTrainTypeForDisplay(trainType)}
        </span>
      )}
    </>
  );
}

export function InlineDateTimeEditor({
  defaultISODateTime,
  onConfirm,
  displaySpanStyles,
  inputBoxStyles,
}: {
  defaultISODateTime: string;
  onConfirm: (newISODateTime: string) => void;
  inputBoxStyles?: string;
  displaySpanStyles?: string;
}) {
  const [isEditing, setIsEditing] = useState(false);
  const [dateTimeISOString, setDateTimeISOString] =
    useState(defaultISODateTime);

  const blurHandler = (e: React.FocusEvent<HTMLInputElement>) => {
    if (e.currentTarget.value) {
      const newISODateTime = withTimeZone(
        e.currentTarget.value as ISOLocalDateTime,
      );
      setDateTimeISOString(newISODateTime);
      onConfirm?.(newISODateTime);
    }
    setIsEditing(false);
  };

  return (
    <>
      {isEditing ? (
        <input
          type="datetime-local"
          value={toLocalDateTime(dateTimeISOString)}
          onBlur={blurHandler}
          onFocus={(e) => e.currentTarget.showPicker()}
          className={inputBoxStyles}
          autoFocus
        />
      ) : (
        <span onClick={() => setIsEditing(true)} className={displaySpanStyles}>
          {toLocalDateTime(dateTimeISOString)}
        </span>
      )}
    </>
  );
}
