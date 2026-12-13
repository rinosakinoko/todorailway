import {
  buildCoverage,
  clipToDay,
  CoverageKind,
  DaySegment,
  ExecutionInterval,
  formatDateTime,
  formatTime,
} from "./activity";

export const TICK_HOURS = [0, 3, 6, 9, 12, 15, 18, 21, 24];

const COVERAGE_COLOR: Record<CoverageKind, string> = {
  single: "bg-sky-500",
  overlap: "bg-blue-800",
  canceled: "bg-gray-400",
};

/** 1日分（0:00〜24:00）の横長の帯。実績がある日だけクリックできる */
export function DayBar({
  dayStart,
  dayEnd,
  intervals,
  selected,
  onSelect,
}: {
  dayStart: Date;
  dayEnd: Date;
  intervals: ExecutionInterval[];
  selected: boolean;
  onSelect: (_segments: DaySegment[]) => void;
}) {
  const dayStartMs = dayStart.getTime();
  // 夏時間などで1日の長さが24時間でない日にも対応するため、実際の長さで割る
  const dayLengthMs = dayEnd.getTime() - dayStartMs;
  const toPercent = (ms: number) => ((ms - dayStartMs) / dayLengthMs) * 100;

  const segments = clipToDay(intervals, dayStartMs, dayEnd.getTime());
  const sections = buildCoverage(segments);
  const clickable = segments.length > 0;

  return (
    <div
      role={clickable ? "button" : undefined}
      tabIndex={clickable ? 0 : undefined}
      aria-pressed={clickable ? selected : undefined}
      onClick={clickable ? () => onSelect(segments) : undefined}
      onKeyDown={
        clickable
          ? (e) => {
              if (e.key === "Enter" || e.key === " ") {
                e.preventDefault();
                onSelect(segments);
              }
            }
          : undefined
      }
      className={`relative h-10 w-full rounded bg-mist-800 ${clickable ? "cursor-pointer outline-sky-300 hover:bg-mist-700 focus-visible:outline-2" : ""} ${selected ? "ring-2 ring-sky-300" : ""}`}
    >
      {/* 3時間ごとの目盛り線 */}
      {TICK_HOURS.slice(1, -1).map((hour) => (
        <div
          key={hour}
          className="absolute top-0 h-full border-l border-white/10"
          style={{ left: `${(hour / 24) * 100}%` }}
        />
      ))}

      {!clickable && (
        <p className="absolute inset-0 flex items-center justify-center text-xs text-white/30">
          記録なし
        </p>
      )}

      {/* 塗り分け（ホバーで時刻を表示） */}
      {sections.map((section) => (
        <div
          key={section.startMs}
          className={`group absolute top-0 h-full hover:brightness-125 ${COVERAGE_COLOR[section.kind]}`}
          style={{
            left: `${toPercent(section.startMs)}%`,
            width: `${toPercent(section.endMs) - toPercent(section.startMs)}%`,
          }}
        >
          <div className="pointer-events-none absolute bottom-full left-1/2 z-10 mb-2 hidden w-max -translate-x-1/2 rounded bg-gray-800 px-2 py-1 text-sm text-white group-hover:block">
            {section.segments.map((segment) => (
              <p key={segment.executionId}>
                {segment.canceled && "[キャンセル] "}
                {segment.scheduleName}: {formatRange(segment)}
              </p>
            ))}
          </div>
        </div>
      ))}

      {/* スケジュール名 */}
      {segments.map((segment) => (
        <p
          key={segment.executionId}
          className="pointer-events-none absolute top-0 flex h-full items-center truncate px-1 text-xs text-white"
          style={{
            left: `${toPercent(segment.clippedStartMs)}%`,
            width: `${toPercent(segment.clippedEndMs) - toPercent(segment.clippedStartMs)}%`,
          }}
        >
          {segment.scheduleName}
        </p>
      ))}
    </div>
  );
}

/** 切り取る前の実績全体の時刻。日をまたぐ場合は日付も付ける */
function formatRange(segment: DaySegment): string {
  const start = new Date(segment.startMs);
  const end = new Date(segment.endMs);
  const sameDay = start.toDateString() === end.toDateString();
  const startText = sameDay ? formatTime(start) : formatDateTime(start);
  if (segment.ongoing) return `${startText} – 実行中`;
  const endText = sameDay ? formatTime(end) : formatDateTime(end);
  return `${startText} – ${endText}`;
}
