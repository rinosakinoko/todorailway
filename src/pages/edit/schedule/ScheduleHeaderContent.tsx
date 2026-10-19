import { t } from "i18next";
import { InlineDateTimeEditor, InlineTextEditor } from "../components";
import { useScheduleEditInfo } from "./infoStore";

import {
  combineLocalDateTime,
  deriveRelativeDateString,
  isLocalDateStr,
  isLocalTimeStr,
  LocalDateStr,
  LocalTimeStr,
  RelativeDateString,
  relativeDateStringToDisplayString,
  relativeDateStringToLocalDateStr,
  splitLocalDateTime,
  toLocalDateTimeString,
  withTimeZone,
} from "../../../utils/time";
import React, { useEffect, useState } from "react";
import { EditMutation } from "../../../backend/useToDoRailway";
import { AnimatePresence, motion } from "motion/react";

type StartDateInfo = {
  startDate: NonNullable<RelativeDateString> | "other";
  startDateDetail: LocalDateStr;
  startTime: LocalTimeStr;
};

const ScheduleHeaderContent = React.memo(
  ({ mutation }: { mutation: EditMutation }) => {
    const mutateSchedule = useScheduleEditInfo((_, m) => m);
    const warnings = useScheduleEditInfo((i) => i.warnings);
    const view = useScheduleEditInfo((i) => i.view);

    const [startDateDetail, startTime] = splitLocalDateTime(
      toLocalDateTimeString(view.startTime),
    );

    const [startDateInfo, setStartDateInfo] = useState<StartDateInfo>({
      startDate: deriveRelativeDateString(startDateDetail) ?? "other",
      startDateDetail,
      startTime,
    });
    useEffect(() => {
      setStartDateInfo({
        startDate: deriveRelativeDateString(startDateDetail) ?? "other",
        startDateDetail,
        startTime,
      });
    }, [startDateDetail, startTime]);

    return (
      <div className="flex h-full flex-col bg-mist-800 px-4 py-8">
        <div className="flex flex-col gap-8">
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
          <div className="flex flex-col gap-2">
            <label htmlFor="startDate">実行日</label>
            <select
              id="startDate"
              value={startDateInfo.startDate}
              className="rounded-md border-none bg-mist-700 p-2 outline-none focus:bg-mist-600"
              onChange={(e) => {
                const value = e.target.value;
                setStartDateInfo({
                  ...startDateInfo,
                  startDate: value as NonNullable<RelativeDateString> | "other",
                });
                const newStartDateDetail = relativeDateStringToLocalDateStr(
                  (value === "other" ? null : value) as RelativeDateString,
                );
                mutateSchedule({
                  kind: "setStartTime",
                  start_time: withTimeZone(
                    combineLocalDateTime(
                      newStartDateDetail ?? startDateInfo.startDateDetail,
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
              {startDateInfo.startDate === "other" && (
                <motion.input
                  id="startDate"
                  type="date"
                  initial={{ opacity: 0, y: -20, height: 0 }}
                  animate={{ opacity: 1, y: 0, height: "auto" }}
                  exit={{ opacity: 0, y: -20, height: 0 }}
                  className="rounded-md border-none bg-mist-700 p-2 outline-none focus:bg-mist-600 [&::-webkit-calendar-picker-indicator]:invert"
                  value={startDateInfo.startDateDetail}
                  onChange={(e) => {
                    const value = e.target.value;
                    if (isLocalDateStr(value)) {
                      setStartDateInfo({
                        ...startDateInfo,
                        startDateDetail: value,
                      });
                    }
                  }}
                />
              )}
            </AnimatePresence>
          </div>
          <div className="flex flex-col gap-2">
            <label htmlFor="startTime">開始時間</label>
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
                }
              }}
            />
          </div>
        </div>
        <p className="flex flex-row items-center justify-start gap-2">
          <span>{t("edit.schedule.startTime")}</span>
          <InlineDateTimeEditor
            defaultLocalISO={toLocalDateTimeString(view.startTime)}
            onConfirm={(newISODateTime) => {
              console.log(
                "newISODateTime",
                newISODateTime,
                withTimeZone(newISODateTime),
              );
              mutateSchedule({
                kind: "setStartTime",
                start_time: withTimeZone(newISODateTime),
              });
            }}
          />
        </p>
        <div>
          <button
            onClick={async () => await mutation.mutateAsync({ kind: "close" })}
          >
            一時保存して中断
          </button>
          <button
            disabled={!(warnings.length === 0)}
            className="disabled:line-through"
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
