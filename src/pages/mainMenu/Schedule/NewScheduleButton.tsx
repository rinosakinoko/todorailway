import { useState } from "react";
import { OperationMutation } from "../../../backend/useToDoRailway";
import {
  combineLocalDateTime,
  isLocalDateStr,
  isLocalTimeStr,
  LocalDateStr,
  LocalTimeStr,
  nowLocal,
  splitLocalDateTime,
  toLocalDateTimeString,
  withTimeZone,
} from "../../../utils/time";
import Modal from "react-modal";
import { AnimatePresence, motion } from "motion/react";
import { UtcString } from "../../../bindings/contracts";

export function NewScheduleButton({
  mutation,
  isEmpty,
}: {
  mutation: OperationMutation;
  isEmpty: boolean;
}) {
  type NewScheduleInfo = {
    name: string;
    startDate: "today" | "tomorrow" | "other";
    startDateDetail: LocalDateStr;
    startTime: LocalTimeStr;
  };
  const [isOpen, setIsOpen] = useState(false);
  const [nameEmptyError, setNameEmptyError] = useState(false);
  const [newScheduleInfo, setNewScheduleInfo] = useState<NewScheduleInfo>({
    name: "",
    startDate: "today",
    startDateDetail: nowLocal()[0],
    startTime: nowLocal()[1],
  });
  return (
    <>
      <div className={`flex w-full flex-col items-center justify-center`}>
        {isOpen || (
          <button
            className={`flex w-full max-w-120 flex-row items-end justify-between rounded-md bg-mist-800 p-4 transition-all hover:scale-105 hover:bg-mist-700 active:scale-95 ${isEmpty ? "not-hover:animate-border-glow" : ""}`}
            onClick={() => setIsOpen(!isOpen)}
          >
            スケジュールを新規作成
          </button>
        )}
      </div>
      <Modal
        isOpen={isOpen}
        onRequestClose={() => setIsOpen(false)}
        overlayClassName="fixed inset-0 bg-black/50"
        className="fixed inset-0 flex items-center justify-center p-4"
      >
        <form
          className="flex w-full max-w-120 flex-col gap-16 rounded-md bg-mist-800 p-4"
          onSubmit={(e) => {
            // 学習メモ：formタグ内のtype="submit"のボタンは、クリックされると強制的にブラウザをリフレッシュしてしまう。だから、e.preventDefault();でリフレッシュを防ぐ！！
            e.preventDefault();

            let startDateLocal = newScheduleInfo.startDateDetail;
            if (newScheduleInfo.startDate === "today") {
              startDateLocal = nowLocal()[0];
            } else if (newScheduleInfo.startDate === "tomorrow") {
              const tomorrowUtc = new Date();
              tomorrowUtc.setDate(tomorrowUtc.getDate() + 1);
              const startDateUtc = toLocalDateTimeString(
                tomorrowUtc.toISOString() as UtcString,
              );
              startDateLocal = splitLocalDateTime(startDateUtc)[0];
            }

            const startDateTime = combineLocalDateTime(
              startDateLocal,
              newScheduleInfo.startTime,
            );
            const startDateTimeWithTZ = withTimeZone(startDateTime);

            if (!newScheduleInfo.name || newScheduleInfo.name.trim() === "") {
              setNameEmptyError(true);
              return;
            }
            mutation.mutate({
              kind: "editNewSchedule",
              name: newScheduleInfo.name,
              start_time: startDateTimeWithTZ,
            });
          }}
        >
          <div className="flex w-full flex-col gap-8">
            <div className="flex flex-col gap-2">
              <label htmlFor="new-schedule-name">名前</label>
              <input
                id="new-schedule-name"
                type="text"
                className={`rounded-md border-none bg-mist-700 p-2 outline-none focus:bg-mist-600 ${
                  nameEmptyError ? "bg-red-500/40" : ""
                }`}
                value={newScheduleInfo.name}
                onChange={(e) => {
                  if (e.target.value.length > 0) setNameEmptyError(false);
                  setNewScheduleInfo({
                    ...newScheduleInfo,
                    name: e.target.value,
                  });
                }}
              />
              {nameEmptyError && (
                <p>
                  <span className="text-sm text-red-500">
                    名前を入力してください
                  </span>
                </p>
              )}
            </div>
            <div className="flex flex-col gap-2">
              <label htmlFor="startDate">実行日</label>
              <select
                value={newScheduleInfo.startDate}
                className="rounded-md border-none bg-mist-700 p-2 outline-none focus:bg-mist-600"
                onChange={(e) => {
                  const value = e.target.value;
                  setNewScheduleInfo({
                    ...newScheduleInfo,
                    startDate: value as "today" | "tomorrow" | "other",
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
                {newScheduleInfo.startDate === "other" && (
                  <motion.input
                    id="startDate"
                    type="date"
                    initial={{ opacity: 0, y: -20, height: 0 }}
                    animate={{ opacity: 1, y: 0, height: "auto" }}
                    exit={{ opacity: 0, y: -20, height: 0 }}
                    className="rounded-md border-none bg-mist-700 p-2 outline-none focus:bg-mist-600 [&::-webkit-calendar-picker-indicator]:invert"
                    value={newScheduleInfo.startDateDetail}
                    onChange={(e) => {
                      const value = e.target.value;
                      if (isLocalDateStr(value)) {
                        setNewScheduleInfo({
                          ...newScheduleInfo,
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
                value={newScheduleInfo.startTime}
                onChange={(e) => {
                  const value = e.target.value;
                  if (isLocalTimeStr(value)) {
                    setNewScheduleInfo({
                      ...newScheduleInfo,
                      startTime: value,
                    });
                  }
                }}
              />
            </div>
          </div>

          <div className="flex flex-row items-center justify-between">
            <button
              onClick={() => setIsOpen(false)}
              type="button"
              className="rounded-md bg-mist-700 px-4 py-2 transition-colors hover:bg-mist-600 active:scale-95"
            >
              キャンセル
            </button>
            <button
              type="submit"
              className="rounded-md bg-sky-600 px-4 py-2 transition-colors hover:bg-sky-500 active:scale-95"
            >
              作成
            </button>
          </div>
        </form>
      </Modal>
    </>
  );
}
