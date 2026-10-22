import { InlineTextEditor } from "../components";
import { useScheduleEditInfo } from "./infoStore";

import {
  combineLocalDateTime,
  deriveRelativeDateString,
  isLocalDateStr,
  isLocalTimeStr,
  LocalDateStr,
  LocalTimeStr,
  RelativeDateString,
  relativeDateStringToLocalDateStr,
  splitLocalDateTime,
  toLocalDateTimeString,
  withTimeZone,
} from "../../../utils/time";
import React, { useEffect, useState } from "react";
import { EditMutation } from "../../../backend/useToDoRailway";
import { AnimatePresence, motion } from "motion/react";
import { ScheduleEditPage } from ".";

import { UtcString } from "../../../bindings/contracts";
import { AlertCircle } from "lucide-react";

type StartDateInfo = {
  startDateRelative: NonNullable<RelativeDateString> | "other";
  startDate: LocalDateStr;
  startTime: LocalTimeStr;
};

const ScheduleHeaderContent = React.memo(function ScheduleHeaderContent({
  mutation,
  page,
  setPage,
}: {
  mutation: EditMutation;
  page: ScheduleEditPage;
  setPage: React.Dispatch<React.SetStateAction<ScheduleEditPage>>;
}) {
  const mutateSchedule = useScheduleEditInfo((_, m) => m);
  const warnings = useScheduleEditInfo((i) => i.warnings);
  const view = useScheduleEditInfo((i) => i.view);
  const warningKinds = warnings.map((w) => w.kind);
  const totalDurationSec = view.trainPaths.reduce((acc, p) => {
    if (p.kind === "trainPath") {
      return (
        acc +
        p.view.timelineElements.reduce(
          (acc2, e) => acc2 + e.segmentSec + e.bufferSec,
          0,
        )
      );
    }
    return acc + p.duration_sec;
  }, 0);

  const [startDate, startTime] = splitLocalDateTime(
    toLocalDateTimeString(view.startTime),
  );

  const [startDateInfo, setStartDateInfo] = useState<StartDateInfo>({
    startDateRelative: deriveRelativeDateString(startDate) ?? "other",
    startDate: startDate,
    startTime,
  });
  useEffect(() => {
    setStartDateInfo({
      startDateRelative: deriveRelativeDateString(startDate) ?? "other",
      startDate,
      startTime,
    });
  }, [startDate, startTime]);

  return (
    <div className="flex h-full flex-col justify-between overflow-auto bg-mist-800 px-4 py-8">
      <div className="flex flex-col gap-4">
        <div className="flex flex-col">
          <label htmlFor="schedule-name-input" className="text-sm">
            名前
          </label>
          <h1>
            <InlineTextEditor
              id="schedule-name-input"
              value={view.name}
              onConfirm={(name) => mutateSchedule({ kind: "setName", name })}
              className={`w-full rounded-md border-none bg-mist-700 p-2 outline-none focus:bg-mist-600`}
            />
          </h1>
        </div>
        <div className="flex flex-col">
          <label htmlFor="startDate" className="text-sm">
            実行日
          </label>
          <select
            id="startDate"
            value={startDateInfo.startDateRelative}
            className="rounded-md border-none bg-mist-700 p-2 outline-none focus:bg-mist-600"
            onChange={(e) => {
              const relative = e.target.value;
              const newStartDate = relativeDateStringToLocalDateStr(
                (relative === "other" ? null : relative) as RelativeDateString,
              );
              setStartDateInfo({
                ...startDateInfo,
                startDate: newStartDate ?? startDateInfo.startDate,
                startDateRelative: relative as
                  | NonNullable<RelativeDateString>
                  | "other",
              });
              mutateSchedule({
                kind: "setStartTime",
                start_time: withTimeZone(
                  combineLocalDateTime(
                    newStartDate ?? startDateInfo.startDate,
                    startDateInfo.startTime,
                  ),
                ),
              });
            }}
          >
            <option id="start-date-today" value="today">
              今日
            </option>
            <option id="start-date-tomorrow" value="tomorrow">
              明日
            </option>
            <option id="start-date-other" value="other">
              その他
            </option>
          </select>

          <AnimatePresence>
            {startDateInfo.startDateRelative === "other" && (
              <motion.input
                id="startDate"
                type="date"
                initial={{ opacity: 0, y: -20, height: 0 }}
                animate={{ opacity: 1, y: 0, height: "auto" }}
                exit={{ opacity: 0, y: -20, height: 0 }}
                className="mt-2 rounded-md border-none bg-mist-700 p-2 outline-none focus:bg-mist-600 [&::-webkit-calendar-picker-indicator]:invert"
                value={startDateInfo.startDate}
                onChange={(e) => {
                  const startDate = e.target.value;
                  if (isLocalDateStr(startDate)) {
                    setStartDateInfo({
                      ...startDateInfo,
                      startDate,
                    });
                    mutateSchedule({
                      kind: "setStartTime",
                      start_time: withTimeZone(
                        combineLocalDateTime(
                          startDate,
                          startDateInfo.startTime,
                        ),
                      ),
                    });
                  }
                }}
              />
            )}
          </AnimatePresence>
        </div>
        <div className="flex flex-col">
          <label htmlFor="startTime" className="text-sm">
            開始時刻
          </label>
          <input
            id="startTime"
            type="time"
            className="rounded-md border-none bg-mist-700 p-2 outline-none focus:bg-mist-600 [&::-webkit-calendar-picker-indicator]:invert"
            value={startDateInfo.startTime}
            onChange={(e) => {
              const value = e.target.value;
              if (isLocalTimeStr(value)) {
                setStartDateInfo({
                  ...startDateInfo,
                  startTime: value,
                });
                mutateSchedule({
                  kind: "setStartTime",
                  start_time: withTimeZone(
                    combineLocalDateTime(startDateInfo.startDate, value),
                  ),
                });
              }
            }}
          />
        </div>
        <div className="flex flex-col">
          <p className="text-sm">終了日時</p>
          <input
            disabled
            id="endTime"
            type="datetime-local"
            className="rounded-md border-none p-2 outline-none disabled:bg-black disabled:text-mist-400 [&::-webkit-calendar-picker-indicator]:invert"
            value={toLocalDateTimeString(
              new Date(
                new Date(view.startTime).getTime() + totalDurationSec * 1000,
              ).toString() as UtcString,
            )}
          />
        </div>
        {warningKinds.includes("invalidScheduleDuration") && (
          <div className="flex flex-row items-center justify-center gap-2 rounded-md border-3 border-red-500/50 p-2">
            <div className="flex animate-bounce items-center justify-center rounded-full bg-red-500/30 p-1 text-sm font-bold text-red-500">
              <AlertCircle size={25} />
            </div>
            <p className="text-lg font-bold">
              1分以上24時間以内で指定してください
            </p>
          </div>
        )}

        <div className="py-8">
          <button
            className="relative flex h-10 w-full flex-row items-center justify-around rounded-md bg-mist-700 py-2 transition-all"
            onClick={() =>
              setPage(
                page === "trainPathOrSpaceTime"
                  ? "task"
                  : "trainPathOrSpaceTime",
              )
            }
          >
            <span
              className={`relative w-1/2 ${page === "trainPathOrSpaceTime" ? "font-bold text-white" : "text-mist-400"}`}
            >
              <span className="absolute inset-0 z-10 flex items-center justify-center">
                トレパス
              </span>
            </span>
            <span
              className={`relative w-1/2 ${page === "task" ? "font-bold text-white" : "text-mist-400"}`}
            >
              <span className="absolute inset-0 z-10 flex items-center justify-center">
                タスク
              </span>
            </span>
            <span
              className={`absolute top-0 left-0 z-0 h-full w-1/2 rounded-md bg-sky-600 transition-transform duration-200 ${
                page === "trainPathOrSpaceTime"
                  ? "translate-x-0"
                  : "translate-x-full"
                // 学習メモ：translate-x-fullのfullは自分の幅が基準。widthとかレイアウト系は親基準だからそこは混同注意！！
              }`}
            />
          </button>
        </div>
      </div>

      <div className="flex w-full flex-col justify-between gap-4">
        {warnings.length > 0 && (
          <div className="flex flex-row items-center justify-center gap-2 rounded-md border-3 border-red-500/50 p-2">
            <div className="flex items-center justify-center rounded-full bg-red-500/30 p-1 text-sm font-bold text-red-500">
              <AlertCircle size={25} />
            </div>
            <p className="text-md font-bold">
              {warnings.length}件エラーがあります
            </p>
          </div>
        )}
        <div className="flex flex-row justify-between">
          <button
            className="rounded-md bg-sky-600 px-4 py-2 transition-all hover:bg-sky-500 not-disabled:hover:scale-105 active:scale-95 disabled:bg-mist-700 disabled:text-mist-400"
            onClick={async () => await mutation.mutateAsync({ kind: "close" })}
          >
            保存して中断
          </button>
          <button
            disabled={!(warnings.length === 0)}
            className="rounded-md bg-sky-600 px-4 py-2 transition-all hover:bg-sky-500 not-disabled:hover:scale-105 active:scale-95 disabled:bg-mist-700 disabled:text-mist-400"
            onClick={async () => {
              try {
                await mutation.mutateAsync({ kind: "finalize" });
              } catch (e) {
                console.error("Error finalizing edit", e);
              }
            }}
          >
            確定保存
          </button>
        </div>
      </div>
    </div>
  );
});

export default ScheduleHeaderContent;
