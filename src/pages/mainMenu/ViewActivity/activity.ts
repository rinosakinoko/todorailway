import {
  ScheduleExecutionView,
  ScheduleView,
} from "../../../bindings/contracts";
import { to2DigitString } from "../../../utils/time";

// 週サマリー用の純粋関数群。日付の境界はすべて端末のローカル時刻で扱う。

/** 実績1件を、終了時刻を確定させた区間として扱うための型 */
export type ExecutionInterval = {
  executionId: string;
  scheduleName: string;
  canceled: boolean;
  /** 終了時刻が未確定（実行中・一時停止中）かどうか */
  ongoing: boolean;
  startMs: number;
  /** 未確定の場合は基準時刻（画面を開いた時刻）で埋める */
  endMs: number;
};

/** ある1日の範囲に切り取った実績区間 */
export type DaySegment = ExecutionInterval & {
  clippedStartMs: number;
  clippedEndMs: number;
};

/**
 * 帯の塗り分け単位。
 * - single: 青の実績が1件
 * - overlap: 青の実績が2件以上重なっている
 * - canceled: キャンセル済みの実績のみ
 */
export type CoverageKind = "single" | "overlap" | "canceled";

export type CoverageSection = {
  startMs: number;
  endMs: number;
  kind: CoverageKind;
  /** この区間に掛かっている実績（ホバー表示用） */
  segments: DaySegment[];
};

/** 指定日時を含む週の月曜 0:00（ローカル時刻） */
export function startOfWeekMonday(date: Date): Date {
  const result = new Date(date.getFullYear(), date.getMonth(), date.getDate());
  const diffFromMonday = (result.getDay() + 6) % 7; // 月曜=0, 日曜=6
  result.setDate(result.getDate() - diffFromMonday);
  return result;
}

/** ローカル日付で n 日ずらす（夏時間の切り替えがあっても 0:00 を保つ） */
export function addDays(date: Date, days: number): Date {
  const result = new Date(date);
  result.setDate(result.getDate() + days);
  return result;
}

/** 週の開始日から7日分の 0:00 を返す */
export function buildWeekDays(weekStart: Date): Date[] {
  return Array.from({ length: 7 }, (_, i) => addDays(weekStart, i));
}

export function toExecutionIntervals(
  executionMetaVec: [ScheduleExecutionView, ScheduleView][],
  nowMs: number,
): ExecutionInterval[] {
  return executionMetaVec.map(([execution, schedule]) => {
    const startMs = new Date(execution.startedUnixMs).getTime();
    const ongoing = execution.finishedUnixMs === null;
    const endMs = ongoing
      ? Math.max(startMs, nowMs)
      : new Date(execution.finishedUnixMs as string).getTime();
    return {
      executionId: execution.executionId,
      scheduleName: schedule.name,
      canceled: execution.state === "canceled",
      ongoing,
      startMs,
      endMs,
    };
  });
}

/** [dayStartMs, dayEndMs] に掛かる部分だけを切り取る。長さ0になるものは除外する */
export function clipToDay(
  intervals: ExecutionInterval[],
  dayStartMs: number,
  dayEndMs: number,
): DaySegment[] {
  return intervals.flatMap((interval) => {
    const clippedStartMs = Math.max(interval.startMs, dayStartMs);
    const clippedEndMs = Math.min(interval.endMs, dayEndMs);
    if (clippedEndMs <= clippedStartMs) return [];
    return [{ ...interval, clippedStartMs, clippedEndMs }];
  });
}

/** 切り取った区間の重なりを調べ、塗り分け単位に分割する */
export function buildCoverage(segments: DaySegment[]): CoverageSection[] {
  const boundaries = [
    ...new Set(segments.flatMap((s) => [s.clippedStartMs, s.clippedEndMs])),
  ].sort((a, b) => a - b);

  const sections: CoverageSection[] = [];
  for (const [i, startMs] of boundaries.slice(0, -1).entries()) {
    const endMs = boundaries[i + 1];
    if (endMs === undefined) continue;
    const active = segments.filter(
      (s) => s.clippedStartMs < endMs && startMs < s.clippedEndMs,
    );
    if (active.length === 0) continue;

    const activeCount = active.filter((s) => !s.canceled).length;
    const kind: CoverageKind =
      activeCount >= 2 ? "overlap" : activeCount === 1 ? "single" : "canceled";
    sections.push({ startMs, endMs, kind, segments: active });
  }
  return sections;
}

/** 「09:05」形式（ローカル時刻） */
export function formatTime(date: Date): string {
  return `${to2DigitString(date.getHours())}:${to2DigitString(date.getMinutes())}`;
}

/** 「12/7 09:05」形式（ローカル時刻） */
export function formatDateTime(date: Date): string {
  return `${date.getMonth() + 1}/${date.getDate()} ${formatTime(date)}`;
}
