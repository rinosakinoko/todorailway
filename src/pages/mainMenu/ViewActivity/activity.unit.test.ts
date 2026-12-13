import { describe, expect, it } from "vitest";
import {
  ScheduleExecutionView,
  ScheduleView,
  UtcString,
} from "../../../bindings/contracts";
import {
  addDays,
  buildCoverage,
  buildWeekDays,
  clipToDay,
  ExecutionInterval,
  startOfWeekMonday,
  toExecutionIntervals,
} from "./activity";

/**  ローカル時刻で日時を作る（テストが実行環境のタイムゾーンに依存しないように）
 * @param y - 年
 * @param m - 月
 * @param d - 日
 * @param h - 時 省略すると0になる
 * @param min - 分 省略すると0になる
 * @returns Dateオブジェクト
 */
const local = (y: number, m: number, d: number, h = 0, min = 0) =>
  new Date(y, m - 1, d, h, min);

const interval = (
  id: string,
  start: Date,
  end: Date,
  canceled = false,
): ExecutionInterval => ({
  executionId: id,
  scheduleName: id,
  canceled,
  ongoing: false,
  startMs: start.getTime(),
  endMs: end.getTime(),
});

describe("startOfWeekMonday", () => {
  it("月曜はその日の0:00を返す", () => {
    expect(startOfWeekMonday(local(2026, 12, 7, 15))).toEqual(
      local(2026, 12, 7),
    );
  });
  it("日曜は直前の月曜を返す", () => {
    expect(startOfWeekMonday(local(2026, 12, 13, 23, 59))).toEqual(
      local(2026, 12, 7),
    );
  });
  it("月をまたいでも直前の月曜を返す", () => {
    expect(startOfWeekMonday(local(2026, 12, 2))).toEqual(local(2026, 11, 30));
  });
});

describe("buildWeekDays", () => {
  it("月曜から日曜までの7日分を返す", () => {
    const days = buildWeekDays(local(2026, 11, 30));
    expect(days).toHaveLength(7);
    expect(days[0]).toEqual(local(2026, 11, 30));
    expect(days[6]).toEqual(local(2026, 12, 6));
  });
});

describe("toExecutionIntervals", () => {
  const schedule = { name: "朝の支度" } as ScheduleView;
  const execution = (
    state: ScheduleExecutionView["state"],
    finished: string | null,
  ): ScheduleExecutionView => ({
    executionId: "e1",
    scheduleId: "s1",
    scheduleVersion: 1,
    state,
    startedUnixMs: "2026-12-07T00:00:00.000Z" as UtcString,
    finishedUnixMs: finished as UtcString | null,
  });

  it("終了時刻がnullなら基準時刻を終了とみなす", () => {
    const now = new Date("2026-12-07T01:00:00.000Z").getTime();
    const [result] = toExecutionIntervals(
      [[execution("running", null), schedule]],
      now,
    );
    expect(result?.ongoing).toBe(true);
    expect(result?.endMs).toBe(now);
  });
  it("キャンセル状態を判別できる", () => {
    const [result] = toExecutionIntervals(
      [[execution("canceled", "2026-12-07T00:30:00.000Z"), schedule]],
      0,
    );
    expect(result?.canceled).toBe(true);
    expect(result?.ongoing).toBe(false);
    expect(result?.scheduleName).toBe("朝の支度");
  });
});

describe("clipToDay", () => {
  const dayStart = local(2026, 12, 7).getTime();
  const dayEnd = addDays(local(2026, 12, 7), 1).getTime();

  it("日をまたぐ実績は当日分だけに切り取られる", () => {
    const segments = clipToDay(
      [interval("a", local(2026, 12, 6, 23), local(2026, 12, 7, 1))],
      dayStart,
      dayEnd,
    );
    expect(segments).toHaveLength(1);
    expect(segments[0]?.clippedStartMs).toBe(dayStart);
    expect(segments[0]?.clippedEndMs).toBe(local(2026, 12, 7, 1).getTime());
  });
  it("翌日0:00ちょうどに終わる・始まる実績は長さ0なので除外される", () => {
    const segments = clipToDay(
      [
        interval("endsAtStart", local(2026, 12, 6, 22), local(2026, 12, 7)),
        interval("startsAtEnd", local(2026, 12, 8), local(2026, 12, 8, 1)),
      ],
      dayStart,
      dayEnd,
    );
    expect(segments).toHaveLength(0);
  });
  it("当日を丸ごと覆う実績は0:00〜24:00になる", () => {
    const segments = clipToDay(
      [interval("long", local(2026, 12, 6), local(2026, 12, 9))],
      dayStart,
      dayEnd,
    );
    expect(segments[0]?.clippedStartMs).toBe(dayStart);
    expect(segments[0]?.clippedEndMs).toBe(dayEnd);
  });
});

describe("buildCoverage", () => {
  const dayStart = local(2026, 12, 7).getTime();
  const dayEnd = addDays(local(2026, 12, 7), 1).getTime();
  const build = (intervals: ExecutionInterval[]) =>
    buildCoverage(clipToDay(intervals, dayStart, dayEnd));

  it("重なりがなければ実績ごとにsingleになる", () => {
    const sections = build([
      interval("a", local(2026, 12, 7, 1), local(2026, 12, 7, 2)),
      interval("b", local(2026, 12, 7, 3), local(2026, 12, 7, 4)),
    ]);
    expect(sections.map((s) => s.kind)).toEqual(["single", "single"]);
  });
  it("重なっている部分はoverlapになる", () => {
    const sections = build([
      interval("a", local(2026, 12, 7, 1), local(2026, 12, 7, 3)),
      interval("b", local(2026, 12, 7, 2), local(2026, 12, 7, 4)),
    ]);
    expect(sections.map((s) => [s.kind, s.segments.length])).toEqual([
      ["single", 1],
      ["overlap", 2],
      ["single", 1],
    ]);
    expect(sections[1]?.startMs).toBe(local(2026, 12, 7, 2).getTime());
    expect(sections[1]?.endMs).toBe(local(2026, 12, 7, 3).getTime());
  });
  it("接しているだけの実績は重なりとみなさない", () => {
    const sections = build([
      interval("a", local(2026, 12, 7, 1), local(2026, 12, 7, 2)),
      interval("b", local(2026, 12, 7, 2), local(2026, 12, 7, 3)),
    ]);
    expect(sections.map((s) => s.kind)).toEqual(["single", "single"]);
  });
  it("キャンセルのみの部分はcanceled、青と重なる部分は青の件数で判定する", () => {
    const sections = build([
      interval("c", local(2026, 12, 7, 1), local(2026, 12, 7, 3), true),
      interval("a", local(2026, 12, 7, 2), local(2026, 12, 7, 4)),
    ]);
    expect(sections.map((s) => s.kind)).toEqual([
      "canceled",
      "single",
      "single",
    ]);
    expect(sections[1]?.segments).toHaveLength(2);
  });
});
