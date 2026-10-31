import dayjs from "dayjs";
import utc from "dayjs/plugin/utc";
import timezone from "dayjs/plugin/timezone";
import { t } from "i18next";
import { UtcString } from "../bindings/contracts";
import { useEffect, useState } from "react";

export function useNow() {
  const [now, setNow] = useState(new Date());

  useEffect(() => {
    let timeoutId: number;

    const tick = () => {
      const now = new Date();
      setNow(now);

      // 次の「ちょうど0ミリ秒」までの残り時間を計算することで精度を上げる
      // 例: 現在が 12:00:00.300 なら、1000 - 300 = 700ミリ秒後に次の実行を予約
      const delay = 1000 - now.getMilliseconds();

      // tickをsetTimeoutで再帰的に呼び出す
      // 全部イベントループに投げるので、再起してもパフォーマンスに影響はない
      timeoutId = window.setTimeout(tick, delay);
      // 学習メモ：setTimeoutの返り値は、Node.jsではNodeJS.Timeout型、ブラウザではnumber型になる。ビルド時にNode.jsのものとして判定されないように明示的にwindow.をつけている。外すとコンパイルエラーになるよ～
    };

    // 初回実行
    tick();

    // クリーンアップ
    return () => clearTimeout(timeoutId);
  }, []);

  return now;
}

export function nowISOString(): UtcString {
  return new Date().toISOString() as UtcString;
}

export function nowLocal(): [LocalDateStr, LocalTimeStr] {
  // todo: 今後、設定ファイルなどからタイムゾーンを取得するように変更する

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

export function devideLocalDateTimeIntoStrings(
  localDateTime: LocalDateTimeStr,
) {
  const [date, time] = localDateTime.split("T");
  const dateInfo = date!.split("-");
  const timeInfo = time!.split(":");
  return {
    year: dateInfo[0],
    month: dateInfo[1],
    day: dateInfo[2],
    hour: timeInfo[0],
    minute: timeInfo[1],
  };
}

export type RelativeDateString = "today" | "tomorrow" | "yesterday" | null;
export function deriveRelativeDateString(
  localDate: LocalDateStr,
): RelativeDateString {
  const today = nowLocal()[0];
  const tomorrow = dayjs(today)
    .add(1, "day")
    .format("YYYY-MM-DD") as LocalDateStr;
  const yesterday = dayjs(today)
    .subtract(1, "day")
    .format("YYYY-MM-DD") as LocalDateStr;

  if (localDate === today) {
    return "today";
  }
  if (localDate === tomorrow) {
    return "tomorrow";
  }
  if (localDate === yesterday) {
    return "yesterday";
  }
  return null;
}

export function relativeDateStringToDisplayString(
  relativeDate: RelativeDateString,
): string | null {
  switch (relativeDate) {
    case "today":
      return t("today");
    case "tomorrow":
      return t("tomorrow");
    case "yesterday":
      return t("yesterday");
    default:
      return null;
  }
}

export function relativeDateStringToLocalDateStr(
  relativeDate: RelativeDateString,
): LocalDateStr | null {
  const today = nowLocal()[0];
  switch (relativeDate) {
    case "today":
      return today;
    case "tomorrow":
      return dayjs(today).add(1, "day").format("YYYY-MM-DD") as LocalDateStr;
    case "yesterday":
      return dayjs(today)
        .subtract(1, "day")
        .format("YYYY-MM-DD") as LocalDateStr;
    default:
      return null;
  }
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

export function LocalDateStrToDisplayString(localDate: LocalDateStr): string {
  const [year, month, day] = localDate.split("-");
  return `${year}/${month}/${day}`;
}

export function withTimeZone(localDateTime: LocalDateTimeStr): UtcString {
  // todo: 今後、設定ファイルなどからタイムゾーンを取得するように変更する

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
