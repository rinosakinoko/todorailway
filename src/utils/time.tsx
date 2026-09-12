import dayjs from "dayjs";
import utc from "dayjs/plugin/utc";
import timezone from "dayjs/plugin/timezone";
import { t } from "i18next";
import { UtcString } from "../bindings/contracts";

export function nowISOString(): UtcString {
  return new Date().toISOString() as UtcString;
}

export type LocalDateTimeStr =
  `${string}-${string}-${string}T${string}:${string}`; // "2026-06-10T04:20"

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
export function localStringIntoObj(isoString: LocalDateTimeStr) {
  const obj = dayjs(isoString);
  return {
    year: obj.year(),
    month: obj.month() + 1, // monthは0始まりなので+1する
    day: obj.date(),
    hour: obj.hour(),
    minute: obj.minute(),
  };
}

export const SECOND_1_HOUR = 60 * 60;
export const SECOND_24_HOURS = 24 * SECOND_1_HOUR;

export function minToSec(min: number): number {
  return min * 60;
}
export function secToMin(sec: number): number {
  return sec / 60;
}
export function secToHourMin(sec: number): { hour: number; min: number } {
  const hour = Math.floor(sec / SECOND_1_HOUR);
  const min = Math.floor((sec % SECOND_1_HOUR) / 60);
  return { hour, min };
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
  const { hour: defaultHour, min: defaultMin } = secToHourMin(defaultValueSec);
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
