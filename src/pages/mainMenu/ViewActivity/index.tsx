import { useMemo, useState } from "react";
import { ChevronLeft, ChevronRight } from "lucide-react";
import { useExecutionMetaVec } from "../../../backend/fetchData";
import { addDays, startOfWeekMonday, toExecutionIntervals } from "./activity";
import { WeekTimetable } from "./WeekTimetable";

export function ViewActivity() {
  // 画面を開いた時刻で固定する（実行中の実績の終了時刻としても使う）
  const [openedAt] = useState(() => new Date());
  const currentWeekStart = useMemo(
    () => startOfWeekMonday(openedAt),
    [openedAt],
  );
  const [weekStart, setWeekStart] = useState(currentWeekStart);
  const isCurrentWeek = weekStart.getTime() >= currentWeekStart.getTime();
  const weekEnd = addDays(weekStart, 7);
  const lastDay = addDays(weekStart, 6);

  const navButtonClass =
    "flex items-center gap-1 rounded-md px-3 py-1 transition-all hover:bg-mist-700 disabled:cursor-not-allowed disabled:opacity-30 disabled:hover:bg-transparent";

  return (
    <section className="flex flex-col gap-6 p-8">
      <header className="flex flex-row items-center justify-between">
        <button
          className={navButtonClass}
          onClick={() => setWeekStart(addDays(weekStart, -7))}
        >
          <ChevronLeft size={20} />
          前週
        </button>
        <h2 className="text-xl font-bold">
          {formatDate(weekStart)} 〜 {formatDate(lastDay)}
        </h2>
        <button
          className={navButtonClass}
          disabled={isCurrentWeek}
          onClick={() => setWeekStart(addDays(weekStart, 7))}
        >
          次週
          <ChevronRight size={20} />
        </button>
      </header>

      {/* 週が変わったら作り直して、前の週のデータが一瞬表示されないようにする */}
      <WeekActivity
        key={weekStart.getTime()}
        weekStart={weekStart}
        weekEnd={weekEnd}
        nowMs={openedAt.getTime()}
      />
    </section>
  );
}

function WeekActivity({
  weekStart,
  weekEnd,
  nowMs,
}: {
  weekStart: Date;
  weekEnd: Date;
  nowMs: number;
}) {
  const { item: executionMetaVec, refetch } = useExecutionMetaVec(
    weekStart.toISOString(),
    weekEnd.toISOString(),
  );

  const intervals = useMemo(
    () =>
      Array.isArray(executionMetaVec)
        ? toExecutionIntervals(executionMetaVec, nowMs)
        : [],
    [executionMetaVec, nowMs],
  );

  if (executionMetaVec === "loading") return <p>読み込み中...</p>;
  if (executionMetaVec === "error")
    return (
      <div className="flex flex-col items-start gap-2">
        <p>記録の読み込みに失敗しました。</p>
        <button
          className="rounded-md bg-sky-600 px-4 py-2 hover:bg-sky-500"
          onClick={() => refetch()}
        >
          再読み込み
        </button>
      </div>
    );

  return (
    <>
      <WeekTimetable weekStart={weekStart} intervals={intervals} />
      {intervals.length === 0 && (
        <p className="text-white/50">この週の記録はありません。</p>
      )}
    </>
  );
}

function formatDate(date: Date): string {
  return `${date.getFullYear()}/${date.getMonth() + 1}/${date.getDate()}`;
}
