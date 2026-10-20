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

type StartDateInfo = {
  startDateRelative: NonNullable<RelativeDateString> | "other";
  startDate: LocalDateStr;
  startTime: LocalTimeStr;
};

const ScheduleHeaderContent = React.memo(
  ({ mutation }: { mutation: EditMutation }) => {
    const mutateSchedule = useScheduleEditInfo((_, m) => m);
    const warnings = useScheduleEditInfo((i) => i.warnings);
    const view = useScheduleEditInfo((i) => i.view);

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
      <div className="flex h-full flex-col justify-between bg-mist-800 px-4 py-8">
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
                  (relative === "other"
                    ? null
                    : relative) as RelativeDateString,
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
              開始時間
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
        </div>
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
    );
  },
);

export default ScheduleHeaderContent;
