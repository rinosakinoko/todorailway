import dayjs from "dayjs";
import utc from "dayjs/plugin/utc";
import timezone from "dayjs/plugin/timezone";

export function nowISOString() {
  return new Date().toISOString();
}

export type ISOLocalDateTime =
  `${string}-${string}-${string}T${string}:${string}`; // "2023-01-01T12:00"
export function withTimeZone(localDateTime: ISOLocalDateTime) {
  // todo: 今後、設定ファイルなどからタイムゾーンを取得するように変更する
  console.warn(
    "暫定的にタイムゾーンを日本に設定しています。今後設定ファイルなどから取得するように変更予定です。",
  );
  dayjs.extend(utc);
  dayjs.extend(timezone);

  const ISOString = dayjs.tz(localDateTime, "Asia/Tokyo").toISOString();
  return ISOString;
}
export function toLocalDateTime(isoString: string): ISOLocalDateTime {
  dayjs.extend(utc);
  dayjs.extend(timezone);

  const localDateTime = dayjs
    .utc(isoString)
    .tz("Asia/Tokyo")
    .format("YYYY-MM-DDTHH:mm") as ISOLocalDateTime;

  return localDateTime;
}
