import { describe, expect, it } from "vitest";
import {
  ScheduleExecutionEvent,
  ScheduleExecutionEventType,
  ScheduleExecutionView,
  ScheduleView,
  TrainPathView,
  UtcString,
} from "../../../bindings/contracts";
import {
  buildExecutionDetail,
  buildPlannedElements,
  clipRange,
  computeAxisRange,
  formatDuration,
  totalPausedMs,
} from "./executionDetail";

const MIN = 60 * 1000;
const local = (h: number, min = 0) => new Date(2026, 11, 7, h, min);
const iso = (date: Date) => date.toISOString() as UtcString;

// 9:00 開始の列車1本、区間2つ（本体20分+バッファ10分、本体30分+バッファ0分）
const trainPath: TrainPathView = {
  id: "p1",
  name: "朝の支度",
  trainType: "local",
  timelineElements: [
    { id: "e1", name: "洗顔", note: null, segmentSec: 20 * 60, bufferSec: 600 },
    { id: "e2", name: "朝食", note: null, segmentSec: 30 * 60, bufferSec: 0 },
  ],
  intervalFromPrevious: null,
  cachedDurationSec: 60 * 60,
  cachedStartTime: iso(local(9)),
};
const schedule: ScheduleView = {
  scheduleId: "s1",
  version: 1,
  name: "平日",
  note: null,
  isArchived: false,
  startTime: iso(local(9)),
  trainPaths: [trainPath],
  tasks: [
    { id: "t1", title: "歯磨き", note: null, elementId: "e1" },
    { id: "t2", title: "薬", note: null, elementId: "e2" },
  ],
  cachedDurationSec: 60 * 60,
};
const execution = (finished: Date | null): ScheduleExecutionView => ({
  executionId: "x1",
  scheduleId: "s1",
  scheduleVersion: 1,
  state: finished ? "completed" : "running",
  startedUnixMs: iso(local(9, 5)),
  finishedUnixMs: finished ? iso(finished) : null,
});
const event = (
  at: Date,
  eventType: ScheduleExecutionEventType,
): ScheduleExecutionEvent => ({
  eventId: `${at.getTime()}`,
  occurredUnixMs: iso(at),
  eventType,
});
const ref = (elementId: string) => ({
  train_path_id: "p1",
  timeline_element_id: elementId,
});

describe("buildPlannedElements", () => {
  it("cachedStartTime から本体とバッファを積み上げる", () => {
    const [first, second] = buildPlannedElements(schedule);
    expect(first?.segment).toEqual({
      startMs: local(9).getTime(),
      endMs: local(9, 20).getTime(),
    });
    expect(first?.buffer).toEqual({
      startMs: local(9, 20).getTime(),
      endMs: local(9, 30).getTime(),
    });
    expect(second?.segment.startMs).toBe(local(9, 30).getTime());
    expect(second?.buffer.endMs).toBe(local(10).getTime());
  });
});

describe("buildExecutionDetail", () => {
  it("途中で終わった実績は、到達しなかった区間を予定の位置に notReached で置く", () => {
    const events = [
      event(local(9, 5), { segmentStart: ref("e1") }),
      event(local(9, 25), { bufferStart: ref("e1") }),
      event(local(9, 40), { taskComplete: { ...ref("e1"), task_id: "t1" } }),
      event(local(9, 45), { timelineElementComplete: ref("e1") }),
    ];
    const detail = buildExecutionDetail(
      execution(local(9, 45)),
      events,
      schedule,
      0,
    );
    const [e1, e2] = detail.actual;
    expect(e1?.status).toBe("done");
    expect(e1?.segment).toEqual({
      startMs: local(9, 5).getTime(),
      endMs: local(9, 25).getTime(),
    });
    expect(e1?.buffer).toEqual({
      startMs: local(9, 25).getTime(),
      endMs: local(9, 45).getTime(),
    });
    expect(e2?.status).toBe("notReached");
    expect(e2?.segment).toEqual(detail.planned[1]?.segment);
  });

  it("実行中の区間は基準時刻までとし、バッファ未到達なら buffer は null", () => {
    const now = local(9, 15).getTime();
    const detail = buildExecutionDetail(
      execution(null),
      [event(local(9, 5), { segmentStart: ref("e1") })],
      schedule,
      now,
    );
    expect(detail.ongoing).toBe(true);
    expect(detail.endMs).toBe(now);
    expect(detail.actual[0]?.status).toBe("inProgress");
    expect(detail.actual[0]?.segment.endMs).toBe(now);
    expect(detail.actual[0]?.buffer).toBeNull();
  });

  it("タスクを完了済みと未完了に分ける", () => {
    const detail = buildExecutionDetail(
      execution(local(10)),
      [event(local(9, 40), { taskComplete: { ...ref("e1"), task_id: "t1" } })],
      schedule,
      0,
    );
    expect(detail.completedTasks).toEqual([
      { taskId: "t1", title: "歯磨き", completedMs: local(9, 40).getTime() },
    ]);
    expect(detail.incompleteTasks).toEqual([{ taskId: "t2", title: "薬" }]);
  });
});

describe("totalPausedMs", () => {
  it("pause から resume までを合計し、再開されない一時停止は終了時刻までとする", () => {
    const events = [
      event(local(9, 10), "pause"),
      event(local(9, 20), "resume"),
      event(local(9, 30), "pause"),
    ];
    expect(totalPausedMs(events, local(9, 35).getTime())).toBe(15 * MIN);
  });
  it("一時停止がなければ 0", () => {
    expect(totalPausedMs([], local(10).getTime())).toBe(0);
  });
});

describe("clipRange", () => {
  const dayStart = local(0).getTime();
  const dayEnd = new Date(2026, 11, 8).getTime();
  it("日をまたぐ区間は当日分だけにする", () => {
    expect(
      clipRange(
        { startMs: dayStart - 30 * MIN, endMs: dayStart + 30 * MIN },
        dayStart,
        dayEnd,
      ),
    ).toEqual({ startMs: dayStart, endMs: dayStart + 30 * MIN });
  });
  it("当日に掛からなければ null", () => {
    expect(
      clipRange({ startMs: dayEnd, endMs: dayEnd + MIN }, dayStart, dayEnd),
    ).toBeNull();
  });
});

describe("computeAxisRange", () => {
  const dayStart = local(0).getTime();
  const dayEnd = new Date(2026, 11, 8).getTime();
  it("両端を正時に揃える", () => {
    expect(
      computeAxisRange(
        [{ startMs: local(9, 5).getTime(), endMs: local(10, 20).getTime() }],
        [],
        dayStart,
        dayEnd,
      ),
    ).toEqual({ startMs: local(9).getTime(), endMs: local(11).getTime() });
  });
  it("ちょうど正時に終わる場合は切り上げない", () => {
    expect(
      computeAxisRange(
        [{ startMs: local(9).getTime(), endMs: local(10).getTime() }],
        [],
        dayStart,
        dayEnd,
      ),
    ).toEqual({ startMs: local(9).getTime(), endMs: local(10).getTime() });
  });
  it("何もなければ null", () => {
    expect(computeAxisRange([], [], dayStart, dayEnd)).toBeNull();
  });
});

describe("formatDuration", () => {
  it("時間と分で表す", () => {
    expect(formatDuration(83 * MIN)).toBe("1時間23分");
    expect(formatDuration(5 * MIN)).toBe("5分");
  });
});
