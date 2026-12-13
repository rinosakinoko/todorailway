import {
  ScheduleExecutionEvent,
  ScheduleExecutionView,
  ScheduleView,
} from "../../../bindings/contracts";

// 1日の詳細画面（予定と実績の比較）用の純粋関数群。

export type TimeRange = { startMs: number; endMs: number };

/** 予定の区間（cachedStartTime を固定の基準にして積み上げたもの） */
export type PlannedElement = {
  elementId: string;
  trainPathName: string;
  elementName: string;
  segment: TimeRange;
  buffer: TimeRange;
};

/**
 * 実績の区間。
 * - done: 完了済み
 * - inProgress: 開始したが完了していない（終わりは実績の終了時刻か基準時刻で埋める）
 * - notReached: 到達しなかった。表示位置は予定と同じ
 */
export type ActualElementStatus = "done" | "inProgress" | "notReached";

export type ActualElement = {
  elementId: string;
  trainPathName: string;
  elementName: string;
  status: ActualElementStatus;
  segment: TimeRange;
  /** バッファに入っていない場合は null */
  buffer: TimeRange | null;
};

export type CompletedTask = {
  taskId: string;
  title: string;
  completedMs: number;
};

export type IncompleteTask = {
  taskId: string;
  title: string;
};

export type ExecutionDetail = {
  scheduleName: string;
  ongoing: boolean;
  startMs: number;
  /** 未終了の場合は基準時刻 */
  endMs: number;
  /** 一時停止していた合計時間。現状は Pause/Resume イベントが記録されないので常に 0 */
  pausedMs: number;
  planned: PlannedElement[];
  actual: ActualElement[];
  completedTasks: CompletedTask[];
  incompleteTasks: IncompleteTask[];
};

type ElementRef = { train_path_id: string; timeline_element_id: string };

/** 予定の区間を、列車ごとの cachedStartTime から積み上げて作る */
export function buildPlannedElements(schedule: ScheduleView): PlannedElement[] {
  return schedule.trainPaths.flatMap((path) => {
    let cursorMs = new Date(path.cachedStartTime).getTime();
    return path.timelineElements.map((elem) => {
      const segmentStartMs = cursorMs;
      const bufferStartMs = segmentStartMs + elem.segmentSec * 1000;
      const endMs = bufferStartMs + elem.bufferSec * 1000;
      cursorMs = endMs;
      return {
        elementId: elem.id,
        trainPathName: path.name,
        elementName: elem.name,
        segment: { startMs: segmentStartMs, endMs: bufferStartMs },
        buffer: { startMs: bufferStartMs, endMs },
      };
    });
  });
}

/** 一時停止していた合計時間。再開されないまま終わった一時停止は endMs までとする */
export function totalPausedMs(
  events: ScheduleExecutionEvent[],
  endMs: number,
): number {
  let total = 0;
  let pausedAtMs: number | null = null;
  for (const event of events) {
    const occurredMs = new Date(event.occurredUnixMs).getTime();
    if (event.eventType === "pause" && pausedAtMs === null) {
      pausedAtMs = occurredMs;
    } else if (event.eventType === "resume" && pausedAtMs !== null) {
      total += occurredMs - pausedAtMs;
      pausedAtMs = null;
    }
  }
  if (pausedAtMs !== null) total += Math.max(0, endMs - pausedAtMs);
  return total;
}

export function buildExecutionDetail(
  execution: ScheduleExecutionView,
  events: ScheduleExecutionEvent[],
  schedule: ScheduleView,
  nowMs: number,
): ExecutionDetail {
  const startMs = new Date(execution.startedUnixMs).getTime();
  const ongoing = execution.finishedUnixMs === null;
  const endMs = ongoing
    ? Math.max(startMs, nowMs)
    : new Date(execution.finishedUnixMs as string).getTime();

  // 区間ごとの実際の時刻をイベントから集める
  const actualTimes = new Map<
    string,
    { segmentStartMs?: number; bufferStartMs?: number; endMs?: number }
  >();
  const completedTaskTimes = new Map<string, number>();
  const timesOf = (ref: ElementRef) => {
    const times = actualTimes.get(ref.timeline_element_id) ?? {};
    actualTimes.set(ref.timeline_element_id, times);
    return times;
  };

  for (const event of events) {
    const occurredMs = new Date(event.occurredUnixMs).getTime();
    const type = event.eventType;
    if (typeof type === "string") continue; // pause / resume / cancel / finish
    if ("segmentStart" in type) {
      timesOf(type.segmentStart).segmentStartMs = occurredMs;
    } else if ("bufferStart" in type) {
      timesOf(type.bufferStart).bufferStartMs = occurredMs;
    } else if ("timelineElementComplete" in type) {
      timesOf(type.timelineElementComplete).endMs = occurredMs;
    } else if ("taskComplete" in type) {
      completedTaskTimes.set(type.taskComplete.task_id, occurredMs);
    }
  }

  const planned = buildPlannedElements(schedule);
  const actual = planned.map((plan): ActualElement => {
    const base = {
      elementId: plan.elementId,
      trainPathName: plan.trainPathName,
      elementName: plan.elementName,
    };
    const times = actualTimes.get(plan.elementId);
    if (times?.segmentStartMs === undefined) {
      return {
        ...base,
        status: "notReached",
        segment: plan.segment,
        buffer: plan.buffer,
      };
    }

    const status = times.endMs === undefined ? "inProgress" : "done";
    const elementEndMs = times.endMs ?? Math.max(times.segmentStartMs, endMs);
    const bufferStartMs = times.bufferStartMs;
    return {
      ...base,
      status,
      segment: {
        startMs: times.segmentStartMs,
        endMs: bufferStartMs ?? elementEndMs,
      },
      buffer:
        bufferStartMs === undefined
          ? null
          : { startMs: bufferStartMs, endMs: elementEndMs },
    };
  });

  const completedTasks: CompletedTask[] = [];
  const incompleteTasks: IncompleteTask[] = [];
  for (const task of schedule.tasks) {
    const completedMs = completedTaskTimes.get(task.id);
    if (completedMs === undefined) {
      incompleteTasks.push({ taskId: task.id, title: task.title });
    } else {
      completedTasks.push({ taskId: task.id, title: task.title, completedMs });
    }
  }

  return {
    scheduleName: schedule.name,
    ongoing,
    startMs,
    endMs,
    pausedMs: totalPausedMs(events, endMs),
    planned,
    actual,
    completedTasks,
    incompleteTasks,
  };
}

/** 区間を [dayStartMs, dayEndMs) に切り取る。掛からなければ null */
export function clipRange(
  range: TimeRange,
  dayStartMs: number,
  dayEndMs: number,
): TimeRange | null {
  const startMs = Math.max(range.startMs, dayStartMs);
  const endMs = Math.min(range.endMs, dayEndMs);
  return endMs > startMs ? { startMs, endMs } : null;
}

/**
 * 表示する縦軸の範囲。渡された区間と時刻をすべて含み、両端を正時に揃える。
 * ただし選んだ日の 0:00〜24:00 からははみ出さない。
 */
export function computeAxisRange(
  ranges: TimeRange[],
  points: number[],
  dayStartMs: number,
  dayEndMs: number,
): TimeRange | null {
  const values = [
    ...ranges.flatMap((r) => [r.startMs, r.endMs]),
    ...points,
  ].filter((v) => dayStartMs <= v && v <= dayEndMs);
  if (values.length === 0) return null;

  const floorHour = new Date(Math.min(...values));
  floorHour.setMinutes(0, 0, 0);
  const ceilHour = new Date(Math.max(...values));
  if (
    ceilHour.getMinutes() !== 0 ||
    ceilHour.getSeconds() !== 0 ||
    ceilHour.getMilliseconds() !== 0
  ) {
    ceilHour.setMinutes(60, 0, 0);
  }
  const startMs = Math.max(floorHour.getTime(), dayStartMs);
  const endMs = Math.min(ceilHour.getTime(), dayEndMs);
  // 一瞬だけの実績でも潰れないよう、最低1時間は確保する
  return endMs > startMs
    ? { startMs, endMs }
    : { startMs, endMs: Math.min(startMs + 60 * 60 * 1000, dayEndMs) };
}

/** 「1時間23分」形式 */
export function formatDuration(ms: number): string {
  const totalMin = Math.floor(ms / 60000);
  const hour = Math.floor(totalMin / 60);
  const min = totalMin % 60;
  return hour > 0 ? `${hour}時間${min}分` : `${min}分`;
}
