import { ExecutionDetailSection } from "./ExecutionDetailSection";
import { formatDayLabel } from "./WeekTimetable";

/** ドロワーに出す1日分の詳細。実績（＝スケジュール）ごとに分けて並べる */
export function DayDetail({
  day,
  dayEnd,
  executions,
  nowMs,
}: {
  day: Date;
  dayEnd: Date;
  executions: { executionId: string; scheduleName: string }[];
  nowMs: number;
}) {
  return (
    <section className="flex flex-col gap-6 px-6 pb-8">
      <h2 className="text-xl font-bold">{formatDayLabel(day)} の記録</h2>
      {executions.map(({ executionId }) => (
        <ExecutionDetailSection
          // 実績ごとに作り直して、前の実績のデータが一瞬表示されないようにする
          key={executionId}
          executionId={executionId}
          dayStartMs={day.getTime()}
          dayEndMs={dayEnd.getTime()}
          nowMs={nowMs}
        />
      ))}
    </section>
  );
}
