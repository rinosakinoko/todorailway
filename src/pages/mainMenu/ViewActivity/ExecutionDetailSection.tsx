import { useMemo } from "react";
import { Check } from "lucide-react";
import { useExecutionByExecutionId } from "../../../backend/fetchData";
import { ExecutionState } from "../../../bindings/contracts";
import { formatDateTime, formatTime } from "./activity";
import {
  ActualElement,
  buildExecutionDetail,
  clipRange,
  CompletedTask,
  computeAxisRange,
  formatDuration,
  PlannedElement,
  TimeRange,
} from "./executionDetail";

/** 縦軸の縮尺（1分あたりの高さ px）。範囲が長い場合はドロワー内でスクロールする */
const PX_PER_MIN = 2;
const MS_PER_HOUR = 60 * 60 * 1000;

const STATE_LABEL: Record<ExecutionState, string> = {
  running: "実行中",
  paused: "一時停止中",
  completed: "完了",
  canceled: "キャンセル",
};

const COLOR = {
  segment: "bg-sky-500",
  buffer: "bg-sky-300",
  notReached: "bg-gray-500",
};

/** 実績1件分の詳細。選んだ日に掛かる部分だけを表示する */
export function ExecutionDetailSection({
  executionId,
  dayStartMs,
  dayEndMs,
  nowMs,
}: {
  executionId: string;
  dayStartMs: number;
  dayEndMs: number;
  nowMs: number;
}) {
  const { item, refetch } = useExecutionByExecutionId(executionId);

  const detail = useMemo(
    () =>
      Array.isArray(item)
        ? {
            state: item[0].state,
            ...buildExecutionDetail(item[0], item[1], item[2], nowMs),
          }
        : null,
    [item, nowMs],
  );

  if (item === "loading") return <p>読み込み中...</p>;
  if (item === "error")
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
  if (detail === null) return <p>記録が見つかりませんでした。</p>;

  // 時刻の表示。選んだ日以外の時刻には日付を付ける
  const fmt = (ms: number) =>
    dayStartMs <= ms && ms < dayEndMs
      ? formatTime(new Date(ms))
      : formatDateTime(new Date(ms));
  const clip = (range: TimeRange) => clipRange(range, dayStartMs, dayEndMs);

  const tasksInDay = detail.completedTasks.filter(
    (t) => dayStartMs <= t.completedMs && t.completedMs < dayEndMs,
  );
  const axis = computeAxisRange(
    [
      ...detail.planned.flatMap((p) => [p.segment, p.buffer]),
      ...detail.actual.flatMap((a) =>
        a.buffer ? [a.segment, a.buffer] : [a.segment],
      ),
    ].flatMap((r) => clip(r) ?? []),
    tasksInDay.map((t) => t.completedMs),
    dayStartMs,
    dayEndMs,
  );

  return (
    <article className="flex flex-col gap-4 rounded-lg bg-mist-900/50 p-4">
      <header className="flex flex-col gap-1">
        <h3 className="text-lg font-bold">{detail.scheduleName}</h3>
        <p className="text-sm text-white/70">
          {STATE_LABEL[detail.state]}・{fmt(detail.startMs)} –{" "}
          {detail.ongoing ? "実行中" : fmt(detail.endMs)}・実行時間{" "}
          {formatDuration(detail.endMs - detail.startMs - detail.pausedMs)}
        </p>
      </header>

      {axis === null ? (
        <p className="text-white/50">この日に表示できる区間はありません。</p>
      ) : (
        <Timeline
          axis={axis}
          planned={detail.planned}
          actual={detail.actual}
          tasks={tasksInDay}
          clip={clip}
          fmt={fmt}
        />
      )}

      {detail.incompleteTasks.length > 0 && (
        <section className="flex flex-col gap-1">
          <h4 className="font-bold">未完了のタスク</h4>
          <ul className="list-inside list-disc text-sm text-white/70">
            {detail.incompleteTasks.map((task) => (
              <li key={task.taskId}>{task.title}</li>
            ))}
          </ul>
        </section>
      )}
    </article>
  );
}

/** 縦向きのタイムライン。左が予定、右が実績 */
function Timeline({
  axis,
  planned,
  actual,
  tasks,
  clip,
  fmt,
}: {
  axis: TimeRange;
  planned: PlannedElement[];
  actual: ActualElement[];
  tasks: CompletedTask[];
  clip: (_range: TimeRange) => TimeRange | null;
  fmt: (_ms: number) => string;
}) {
  const toPx = (ms: number) => ((ms - axis.startMs) / 60000) * PX_PER_MIN;
  const height = toPx(axis.endMs);
  const hourMarks: number[] = [];
  for (let ms = axis.startMs; ms <= axis.endMs; ms += MS_PER_HOUR) {
    hourMarks.push(ms);
  }

  const block = (
    key: string,
    range: TimeRange,
    color: string,
    tooltip: string[],
    tooltipAlign: "left" | "right",
    label?: string,
  ) => {
    const clipped = clip(range);
    if (clipped === null) return null;
    const blockHeight = Math.max(
      2,
      toPx(clipped.endMs) - toPx(clipped.startMs),
    );
    return (
      <div
        key={key}
        className={`group absolute right-1 left-1 rounded-sm hover:z-20 hover:brightness-125 ${color}`}
        style={{ top: toPx(clipped.startMs), height: blockHeight }}
      >
        {label && blockHeight >= 16 && (
          <span className="pointer-events-none absolute inset-0 flex items-center justify-center text-xs text-white">
            {label}
          </span>
        )}
        <div
          className={`pointer-events-none absolute top-full z-20 mt-1 hidden w-max max-w-64 rounded bg-gray-800 px-2 py-1 text-sm text-white group-hover:block ${tooltipAlign === "left" ? "left-0" : "right-0"}`}
        >
          {tooltip.map((line) => (
            <p key={line}>{line}</p>
          ))}
        </div>
      </div>
    );
  };

  const rangeText = (label: string, range: TimeRange | null) =>
    range
      ? `${label} ${fmt(range.startMs)} – ${fmt(range.endMs)}`
      : `${label} –`;

  return (
    <div className="flex flex-col gap-1">
      <div className="flex flex-row gap-2 text-sm text-white/70">
        <div className="w-12 shrink-0" />
        <p className="flex-1 text-center">予定</p>
        <p className="flex-1 text-center">実績</p>
      </div>

      <div className="flex flex-row gap-2">
        {/* 正時のラベル */}
        <div className="relative w-12 shrink-0" style={{ height }}>
          {hourMarks.map((ms) => (
            <span
              key={ms}
              className="absolute right-0 -translate-y-1/2 text-xs text-white/50"
              style={{ top: toPx(ms) }}
            >
              {formatTime(new Date(ms))}
            </span>
          ))}
        </div>

        {/* 予定 */}
        <Column height={height} hourMarks={hourMarks} toPx={toPx}>
          {planned.map((p) => {
            const tooltip = [
              `${p.trainPathName} / ${p.elementName}`,
              rangeText("本体", p.segment),
              rangeText("バッファ", p.buffer),
            ];
            return [
              block(
                `${p.elementId}-s`,
                p.segment,
                COLOR.segment,
                tooltip,
                "left",
              ),
              block(
                `${p.elementId}-b`,
                p.buffer,
                COLOR.buffer,
                tooltip,
                "left",
              ),
            ];
          })}
        </Column>

        {/* 実績 */}
        <Column height={height} hourMarks={hourMarks} toPx={toPx}>
          {actual.map((a) => {
            const title = `${a.trainPathName} / ${a.elementName}`;
            if (a.status === "notReached") {
              const tooltip = [
                title,
                "未実施",
                rangeText("予定", {
                  startMs: a.segment.startMs,
                  endMs: (a.buffer ?? a.segment).endMs,
                }),
              ];
              return [
                block(
                  `${a.elementId}-s`,
                  a.segment,
                  COLOR.notReached,
                  tooltip,
                  "right",
                  "未実施",
                ),
                a.buffer &&
                  block(
                    `${a.elementId}-b`,
                    a.buffer,
                    COLOR.notReached,
                    tooltip,
                    "right",
                  ),
              ];
            }
            const tooltip = [
              a.status === "inProgress" ? `${title}（実行中）` : title,
              rangeText("本体", a.segment),
              rangeText("バッファ", a.buffer),
            ];
            return [
              block(
                `${a.elementId}-s`,
                a.segment,
                COLOR.segment,
                tooltip,
                "right",
              ),
              a.buffer &&
                block(
                  `${a.elementId}-b`,
                  a.buffer,
                  COLOR.buffer,
                  tooltip,
                  "right",
                ),
            ];
          })}

          {/* 完了したタスク */}
          {tasks.map((task) => (
            <div
              key={task.taskId}
              className="group absolute right-1 z-10 -translate-y-1/2 rounded-full bg-green-600 p-0.5 hover:z-30"
              style={{ top: toPx(task.completedMs) }}
            >
              <Check size={12} />
              <div className="pointer-events-none absolute top-full right-0 mt-1 hidden w-max max-w-64 rounded bg-gray-800 px-2 py-1 text-sm text-white group-hover:block">
                {task.title}（{fmt(task.completedMs)} 完了）
              </div>
            </div>
          ))}
        </Column>
      </div>
    </div>
  );
}

function Column({
  height,
  hourMarks,
  toPx,
  children,
}: {
  height: number;
  hourMarks: number[];
  toPx: (_ms: number) => number;
  children: React.ReactNode;
}) {
  return (
    <div className="relative flex-1 rounded bg-mist-800" style={{ height }}>
      {hourMarks.map((ms) => (
        <div
          key={ms}
          className="absolute right-0 left-0 border-t border-white/10"
          style={{ top: toPx(ms) }}
        />
      ))}
      {children}
    </div>
  );
}
