import { addDays, buildWeekDays, ExecutionInterval } from "./activity";
import { DayBar, TICK_HOURS } from "./DayBar";

const WEEKDAY_LABELS = ["日", "月", "火", "水", "木", "金", "土"];

/** 1日分の横長の帯を7日分縦に並べたタイムテーブル */
export function WeekTimetable({
  weekStart,
  intervals,
}: {
  weekStart: Date;
  intervals: ExecutionInterval[];
}) {
  return (
    <div className="flex w-full flex-col gap-2 p-2">
      {/* 3時間ごとの時刻ラベル */}
      <div className="flex flex-row gap-4">
        <div className="w-20 shrink-0" />
        <div className="relative h-5 w-full text-xs text-white/50">
          {TICK_HOURS.map((hour) => (
            <span
              key={hour}
              className="absolute -translate-x-1/2 text-nowrap"
              style={{ left: `${(hour / 24) * 100}%` }}
            >
              {hour}:00
            </span>
          ))}
        </div>
      </div>

      {buildWeekDays(weekStart).map((day) => (
        <div key={day.getTime()} className="flex flex-row items-center gap-4">
          <p className="w-20 shrink-0 text-right text-nowrap">
            {day.getMonth() + 1}/{day.getDate()}（{WEEKDAY_LABELS[day.getDay()]}
            ）
          </p>
          <DayBar
            dayStart={day}
            dayEnd={addDays(day, 1)}
            intervals={intervals}
          />
        </div>
      ))}
    </div>
  );
}
