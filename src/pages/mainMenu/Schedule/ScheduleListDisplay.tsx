import { useDraftScheduleList, useScheduleList } from "../../../backend";
import { AnimatePresence, motion } from "motion/react";
import { DrawerControls } from "./../PageWithDrawer";

import { useState } from "react";
import {
  OperationMutation,
  useToDoRailway,
} from "../../../backend/useToDoRailway";
import {
  DraftScheduleSummary,
  ScheduleSummary,
  UtcString,
} from "../../../bindings/contracts";
import {
  deriveRelativeDateString,
  LocalDateTimeStr,
  splitLocalDateTime,
  toLocalDateTimeString,
} from "../../../utils/time";
import { Play } from "lucide-react";

export function ScheduleListDisplay({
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
        {[...list.schedules, ...draftList.draftSchedules]
          .sort(
            (a, b) =>
              new Date(a.startTime).getTime() - new Date(b.startTime).getTime(),
          )
          .map((s) => {
            const schedule = standardizeSchedule(s);

            return (
              <motion.li
                className="flex w-full justify-center"
                key={schedule.itemId}
                initial={{ opacity: 0, x: 10 }}
                animate={{ opacity: 1, x: 0 }}
                exit={{ opacity: 0, x: 10 }}
              >
                <button
                  className={`flex w-full max-w-120 flex-row items-end justify-between rounded-md bg-mist-800 p-4 transition-all hover:scale-105 hover:bg-mist-700 active:scale-95 ${
                    selectedScheduleId !== schedule.itemId && isOpen
                      ? "opacity-30"
                      : "opacity-100"
                  }`}
                  onClick={() => {
                    setSelectedScheduleId(schedule.itemId);
                    setDrawerContent(
                      <ScheduleDrawerContent scheduleId={schedule.itemId} />,
                    );
                    openDrawer();
                  }}
                >
                  <article className="flex w-full flex-row items-end justify-between">
                    <div className="flxe flex-col items-center justify-start text-left">
                      <h3 className="mb-4 text-3xl font-bold">
                        {schedule.name}
                      </h3>
                      <div className="flex flex-col items-start">
                        <p className="flex flex-row items-center gap-2">
                          {deriveRelativeDateString(
                            splitLocalDateTime(schedule.startTime)[0],
                          ) && (
                            <span className="">
                              {deriveRelativeDateString(
                                splitLocalDateTime(schedule.startTime)[0],
                              )}
                            </span>
                          )}
                          <span className="text-mist-400">
                            {splitLocalDateTime(schedule.startTime)[0]}
                          </span>
                        </p>
                        <p className="flex flex-row items-end gap-2">
                          <span className="text-2xl font-bold">
                            {splitLocalDateTime(schedule.startTime)[1]}
                          </span>

                          {schedule.type === "schedule" && (
                            <span className="flex flex-row items-center gap-1 font-bold text-mist-400">
                              <Play size={16} strokeWidth={3} />
                              {splitLocalDateTime(schedule.endTime)[1]}
                            </span>
                          )}
                        </p>
                      </div>
                    </div>
                    <div>
                      <span className="text-mist-400">
                        {new Date().getTime() -
                          new Date(schedule.startTime).getTime() >
                        0
                          ? "過去"
                          : "未来"}
                      </span>
                    </div>
                  </article>
                </button>
              </motion.li>
            );
          })}
      </AnimatePresence>
    </ul>
  );
}

type StandardizedSchedule = {
  itemId: string;
  name: string;
  startTime: LocalDateTimeStr;
} & (
  | { type: "draftSchedule" }
  | { type: "schedule"; endTime: LocalDateTimeStr }
);
function standardizeSchedule(
  schedule: ScheduleSummary | DraftScheduleSummary,
): StandardizedSchedule {
  if (isScheduleSummary(schedule)) {
    const start = new Date(schedule.startTime);
    console.log("start", start);
    const endTime = new Date(
      start.getTime() + schedule.cachedDurationSec * 1000, // ミリ秒換算
    ).toISOString() as UtcString;
    console.log("endTime", endTime);
    return {
      itemId: schedule.scheduleId,
      name: schedule.name,
      startTime: toLocalDateTimeString(schedule.startTime),
      endTime: toLocalDateTimeString(endTime),

      type: "schedule",
    };
  }
  return {
    itemId: schedule.draftScheduleId,
    name: schedule.name,
    startTime: toLocalDateTimeString(schedule.startTime),
    type: "draftSchedule",
  };
}

function isScheduleSummary(
  schedule: ScheduleSummary | DraftScheduleSummary,
): schedule is ScheduleSummary {
  return "scheduleId" in schedule;
}

function ScheduleDrawerContent({ scheduleId }: { scheduleId: string }) {
  const { operationMutation } = useToDoRailway();
  return (
    <div>
      <button
        className="rounded-md bg-sky-600 px-4 py-2 transition-colors hover:bg-sky-500 active:scale-95"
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
