import dayjs from "dayjs";
import utc from "dayjs/plugin/utc";
import timezone from "dayjs/plugin/timezone";
import { t } from "i18next";
import { UtcString } from "../bindings/contracts";
import { useEffect, useState } from "react";

export function useNow() {
  const [now, setNow] = useState(new Date());

  // setIntervalだと遅延が生じるので、requestAnimationFrameでほぼ正確に1秒ごと更新するようにする
  useEffect(() => {
    let animationFrameId: number;
    const updateTimer = () => {
      setNow(new Date());
      // 次の描画タイミングで再度呼び出す（ループさせる）
      animationFrameId = requestAnimationFrame(updateTimer);
    };

    // ループ開始
    animationFrameId = requestAnimationFrame(updateTimer);

    // クリーンアップ
    return () => cancelAnimationFrame(animationFrameId);
  }, []);

  return now;
}

export function nowISOString(): UtcString {
  return new Date().toISOString() as UtcString;
}

export function nowLocal(): [LocalDateStr, LocalTimeStr] {
  // todo: 今後、設定ファイルなどからタイムゾーンを取得するように変更する
  console.warn(
    "暫定的にタイムゾーンを日本に設定しています。今後設定ファイルなどから取得するように変更予定です。",
  );

  dayjs.extend(utc);
  dayjs.extend(timezone);
  const localDateTime = dayjs().tz("Asia/Tokyo").format("YYYY-MM-DDTHH:mm");
  const [localDate, localTime] = localDateTime.split("T");
  return [localDate as LocalDateStr, localTime as LocalTimeStr];
}

export type LocalDateTimeStr =
  `${string}-${string}-${string}T${string}:${string}`; // "2026-06-10T04:20"

export type LocalDateStr = `${string}-${string}-${string}`; // "2026-06-10"
export type LocalTimeStr = `${string}:${string}`; // "04:20"
export function isLocalDateTimeStr(str: string): str is LocalDateTimeStr {
  const regex = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/;
  return regex.test(str);
}
export function isLocalDateStr(str: string): str is LocalDateStr {
  const regex = /^\d{4}-\d{2}-\d{2}$/;
  return regex.test(str);
}

export function deriveRelativeDateString(
  localDate: LocalDateStr,
): string | null {
  const today = nowLocal()[0];
  const tomorrow = dayjs(today)
    .add(1, "day")
    .format("YYYY-MM-DD") as LocalDateStr;
  const yesterday = dayjs(today)
    .subtract(1, "day")
    .format("YYYY-MM-DD") as LocalDateStr;

  if (localDate === today) {
    return t("today");
  }
  if (localDate === tomorrow) {
    return t("tomorrow");
  }
  if (localDate === yesterday) {
    return t("yesterday");
  }
  return null;
}

export function isLocalTimeStr(str: string): str is LocalTimeStr {
  const regex = /^\d{2}:\d{2}$/;
  return regex.test(str);
}

export function combineLocalDateTime(
  date: LocalDateStr,
  time: LocalTimeStr,
): LocalDateTimeStr {
  return `${date}T${time}` as LocalDateTimeStr;
}

export function splitLocalDateTime(
  localDateTime: LocalDateTimeStr,
): [LocalDateStr, LocalTimeStr] {
  const [date, time] = localDateTime.split("T");
  return [date as LocalDateStr, time as LocalTimeStr];
}

export function withTimeZone(localDateTime: LocalDateTimeStr): UtcString {
  // todo: 今後、設定ファイルなどからタイムゾーンを取得するように変更する
  console.warn(
    "暫定的にタイムゾーンを日本に設定しています。今後設定ファイルなどから取得するように変更予定です。",
  );
  dayjs.extend(utc);
  dayjs.extend(timezone);

  const ISOString = dayjs.tz(localDateTime, "Asia/Tokyo").toISOString();
  return ISOString as UtcString;
}
export function toLocalDateTimeString(utcStr: UtcString): LocalDateTimeStr {
  dayjs.extend(utc);
  dayjs.extend(timezone);

  const localDateTime = dayjs
    .utc(utcStr)
    .tz("Asia/Tokyo")
    .format("YYYY-MM-DDTHH:mm") as LocalDateTimeStr;

  return localDateTime;
}
export type LocalDateTimeObj = {
  year: number;
  month: number;
  day: number;
  hour: number;
  minute: number;
  second: number;
};
export function localStringIntoObj(
  isoString: LocalDateTimeStr,
): LocalDateTimeObj {
  const obj = dayjs(isoString);
  return {
    year: obj.year(),
    month: obj.month() + 1, // monthは0始まりなので+1する
    day: obj.date(),
    hour: obj.hour(),
    minute: obj.minute(),
    second: obj.second(),
  };
}
export function utcStringIntoLocalObj(utcString: UtcString): LocalDateTimeObj {
  dayjs.extend(utc);
  dayjs.extend(timezone);

  const localDateTime = dayjs
    .utc(utcString)
    .tz("Asia/Tokyo")
    .format("YYYY-MM-DDTHH:mm") as LocalDateTimeStr;

  return localStringIntoObj(localDateTime);
}

export const SECOND_1_HOUR = 60 * 60;
export const SECOND_24_HOURS = 24 * SECOND_1_HOUR;

export function minToSec(min: number): number {
  return min * 60;
}
export function secToMin(sec: number): number {
  return sec / 60;
}
export function secToHourMinSec(sec: number): {
  hour: number;
  min: number;
  sec: number;
} {
  const hour = Math.floor(sec / SECOND_1_HOUR);
  const min = Math.floor((sec % SECOND_1_HOUR) / 60);
  const second = Math.floor(sec % 60);
  return { hour, min, sec: second };
}
export function secToHourMinSecString(sec: number): string {
  const { hour, min, sec: second } = secToHourMinSec(sec);
  const hourStr = hour > 0 ? `${hour}:` : "";
  const minStr = to2DigitString(min) + ":";
  const secStr = to2DigitString(second);
  return `${hourStr}${minStr}${secStr}`;
}
export function to2DigitString(num: number): string {
  return num < 10 ? `0${num}` : `${num}`;
}
export function hourToMin(hour: number): number {
  return hour * 60;
}

export function DurationInput({
  defaultValueSec,
  blurHandler,
}: {
  defaultValueSec: number;
  blurHandler: (durationSec: number) => void;
}) {
  const MAX_MINUTES = 59;
  const MAX_HOURS = 23;
  const { hour: defaultHour, min: defaultMin } =
    secToHourMinSec(defaultValueSec);
  const handleHour = (newHour: number) => {
    blurHandler(minToSec(hourToMin(newHour) + defaultMin));
  };
  const handleMin = (newMin: number) => {
    blurHandler(minToSec(hourToMin(defaultHour) + newMin));
  };
  return (
    <>
      <input
        type="number"
        defaultValue={defaultHour}
        min={0}
        max={MAX_HOURS}
        step={1}
        onBlur={(e) => {
          const newHour = Number(e.currentTarget.value);
          if (!isNaN(newHour)) {
            handleHour(newHour);
          }
        }}
      />
      <span>{t("hours")}</span>
      <input
        type="number"
        defaultValue={defaultMin}
        min={0}
        max={MAX_MINUTES}
        step={1}
        onBlur={(e) => {
          const newMinute = Number(e.currentTarget.value);
          if (!isNaN(newMinute)) {
            handleMin(newMinute);
          }
        }}
      />
      <span>{t("minutes")}</span>
    </>
  );
}
