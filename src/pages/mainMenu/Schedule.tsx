import { t } from "i18next";
import {
  OperationMutation,
  useToDoRailway,
} from "../../backend/useToDoRailway";
import { useDraftScheduleList, useScheduleList } from "../../backend";
import { AnimatePresence, motion } from "motion/react";
import { DrawerControls, PageWithDrawer } from "./PageWithDrawer";

import { useState } from "react";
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
} from "../../utils/time";
import { UtcString } from "../../bindings/contracts";
import Modal from "react-modal";

export function Schedule({ mutation }: { mutation: OperationMutation }) {
  return (
    <PageWithDrawer>
      {(ctrls) => (
        <article className="flex flex-col items-center justify-center gap-8 p-8">
          <h2 className="sr-only">{t("mainMenu.schedule.pageTitle")}</h2>

          <ScheduleListDisplay mutation={mutation} drawerControls={ctrls} />
          {ctrls.isOpen || <NewScheduleButton mutation={mutation} />}
        </article>
      )}
    </PageWithDrawer>
  );
}

function ScheduleListDisplay({
  mutation,
  drawerControls: { openDrawer, setDrawerContent, isOpen },
}: {
  mutation: OperationMutation;
  drawerControls: DrawerControls;
}) {
  const { list } = useScheduleList();
  const { list: draftList, refetch } = useDraftScheduleList();
  const [selectedScheduleId, setSelectedScheduleId] = useState<string | null>(
    null,
  );

  if (list === "loading" || draftList === "loading") return <p>Loading...</p>;
  if (list === "error" || draftList === "error")
    return <p>Error loading schedule list.</p>;

  return (
    <ul className="flex w-full flex-col items-center gap-8">
      <AnimatePresence>
        {list.schedules
          .sort(
            (a, b) =>
              new Date(a.startTime).getTime() - new Date(b.startTime).getTime(),
          )
          .map((s) => (
            <motion.li
              className="flex w-full justify-center"
              key={s.scheduleId}
              initial={{ opacity: 0, x: 10 }}
              animate={{ opacity: 1, x: 0 }}
              exit={{ opacity: 0, x: 10 }}
            >
              <button
                className={`flex w-full max-w-120 flex-row items-end justify-between rounded-md bg-mist-800 p-4 transition-all hover:scale-105 hover:bg-mist-700 active:scale-95 ${
                  selectedScheduleId !== s.scheduleId && isOpen
                    ? "opacity-30"
                    : "opacity-100"
                }`}
                onClick={() => {
                  setSelectedScheduleId(s.scheduleId);
                  setDrawerContent(
                    <ScheduleDrawerContent scheduleId={s.scheduleId} />,
                  );
                  openDrawer();
                }}
              >
                <div className="flxe flex-col items-start justify-start text-left">
                  <h3 className="text-2xl">{s.name}</h3>
                  <p className="text-sm text-mist-400">分</p>
                  <p className="text-sm text-mist-400">{s.startTime}</p>
                </div>
                <div></div>
              </button>
            </motion.li>
          ))}
      </AnimatePresence>
    </ul>
  );
}

function ScheduleDrawerContent({ scheduleId }: { scheduleId: string }) {
  const { operationMutation } = useToDoRailway();
  return (
    <div>
      <button
        onClick={() =>
          operationMutation.mutate({
            kind: "initDispatchSession",
            schedule_id: scheduleId,
          })
        }
      >
        出発！
      </button>
      <AnimatePresence mode="wait">
        <motion.div
          key={scheduleId}
          initial={{ opacity: 0, y: -10 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: 10 }}
        >
          <p>未実装 {scheduleId}</p>
        </motion.div>
      </AnimatePresence>
    </div>
  );
}

function NewScheduleButton({ mutation }: { mutation: OperationMutation }) {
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
      <div className="flex w-full flex-col items-center justify-center">
        {isOpen || (
          <button
            className="flex w-full max-w-120 flex-row items-end justify-between rounded-md bg-mist-800 p-4 transition-all hover:scale-105 hover:bg-mist-700 active:scale-95"
            onClick={() => setIsOpen(!isOpen)}
          >
            新規作成
          </button>
        )}
      </div>
      <Modal
        isOpen={isOpen}
        onRequestClose={() => setIsOpen(false)}
        overlayClassName="fixed inset-0 bg-black/50"
        className="fixed inset-0 flex items-center justify-center p-4"
      >
        <div className="flex w-full max-w-120 flex-col gap-12 rounded-md bg-mist-800 p-4">
          <div className="flex w-full flex-col gap-8">
            <div className="flex flex-col gap-2">
              <label htmlFor="name">名前</label>
              <input
                id="name"
                type="text"
                className={`rounded-md border-none bg-mist-700 p-2 outline-none focus:bg-mist-600 ${
                  nameEmptyError ? "bg-red-500/40" : ""
                }`}
                value={newScheduleInfo.name}
                onChange={(e) => {
                  e.target.value.length > 0 && setNameEmptyError(false);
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
            <button onClick={() => setIsOpen(false)}>キャンセル</button>
            <button
              onClick={() => {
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

                if (
                  !newScheduleInfo.name ||
                  newScheduleInfo.name.trim() === ""
                ) {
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
              作成
            </button>
          </div>
        </div>
      </Modal>
    </>
  );
}
