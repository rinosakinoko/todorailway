import { useDraftScheduleList, useScheduleList } from "../../../backend";
import { AnimatePresence, motion } from "motion/react";
import { DrawerControls } from "./../PageWithDrawer";

import { useMemo, useState } from "react";
import { useToDoRailway } from "../../../backend/useToDoRailway";
import {
  DraftScheduleSummary,
  ScheduleSummary,
  UtcString,
} from "../../../bindings/contracts";
import {
  deriveRelativeDateString,
  LocalDateTimeStr,
  secToMin,
  splitLocalDateTime,
  toLocalDateTimeString,
  useNow,
} from "../../../utils/time";
import { Play } from "lucide-react";

export function ScheduleListDisplay({
  drawerControls: { closeDrawer, openDrawer, setDrawerContent, isOpen },
}: {
  drawerControls: DrawerControls;
}) {
  const { mutTodorailwayDatabase } = useToDoRailway();
  const { list, refetch: refetchSchedule } = useScheduleList();
  const { list: draftList, refetch: refetchDraft } = useDraftScheduleList();
  const refetch = async () => {
    await refetchSchedule();
    await refetchDraft();
  };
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
              <ScheduleListItem
                schedule={schedule}
                selectedScheduleId={selectedScheduleId}
                drawerIsOpen={isOpen}
                onClick={() => {
                  setSelectedScheduleId(schedule.key);
                  setDrawerContent(
                    <ScheduleDrawerContent
                      deleteFn={async () => {
                        if (schedule.kind === "draftSchedule") {
                          await mutTodorailwayDatabase.deleteDraftSchedule(
                            schedule.draftScheduleId,
                          );
                          await refetch();
                          closeDrawer();
                        }
                      }}
                      schedule={schedule}
                    />,
                  );
                  openDrawer();
                }}
              />
            );
          })}
      </AnimatePresence>
    </ul>
  );
}

function ScheduleListItem({
  schedule,
  selectedScheduleId,
  onClick,
  drawerIsOpen,
}: {
  schedule: StandardizedSchedule;
  selectedScheduleId: string | null;
  onClick: () => void;
  drawerIsOpen: boolean;
}) {
  return (
    <motion.li
      className="flex w-full justify-center"
      key={schedule.key}
      initial={{ opacity: 0, x: 10 }}
      animate={{ opacity: 1, x: 0 }}
      exit={{ opacity: 0, width: 0, transition: { duration: 0.5 } }}
    >
      <button
        className={`flex w-full max-w-120 flex-row items-end justify-between rounded-md bg-mist-800 p-4 transition-all hover:scale-105 hover:bg-mist-700 active:scale-95 ${
          selectedScheduleId !== schedule.key && drawerIsOpen
            ? "opacity-30"
            : "opacity-100"
        }`}
        onClick={onClick}
      >
        <article className="flex w-full flex-col items-start justify-between">
          <h3 className="mb-4 line-clamp-1 max-w-full text-2xl font-bold text-ellipsis">
            {schedule.name}
          </h3>
          <div className="flex w-full flex-row items-end justify-between">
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

                {schedule.kind === "schedule" && (
                  <span className="flex flex-row items-center gap-1 font-bold text-mist-400">
                    <Play size={16} strokeWidth={3} />
                    {splitLocalDateTime(schedule.endTime)[1]}
                  </span>
                )}
              </p>
            </div>
            <DelayInfo schedule={schedule} />
          </div>
        </article>
      </button>
    </motion.li>
  );
}

function DelayInfo({ schedule }: { schedule: StandardizedSchedule }) {
  const now = useNow();
  //  秒が変わった時だけ計算が走るように useMemo で最適化
  const delay = useMemo(() => {
    return new Date().getTime() - new Date(schedule.startTime).getTime();
  }, [now.getSeconds()]); // 秒数(0〜59)が変わった時だけ実行

  return (
    <div>
      {schedule.kind === "draftSchedule" ? (
        <p className="p-2">
          <span className="rounded-md border-2 border-yellow-600/50 bg-yellow-700/50 p-2 text-yellow-400">
            編集中
          </span>
        </p>
      ) : (
        <span className="text-mist-400">
          {delay < 0 ? (
            <p className="flex flex-row items-end justify-center gap-2">
              <span>開始まで</span>
              <span className="text-4xl font-bold text-white">
                {-Math.floor(secToMin(delay / 1000))}
              </span>
              <span>分</span>
            </p>
          ) : (
            <p className="flex flex-row items-end justify-center gap-2">
              <span>遅延</span>
              <span className="text-4xl font-bold text-red-500">
                {Math.floor(secToMin(delay / 1000))}
              </span>
              <span>分</span>
            </p>
          )}
        </span>
      )}
    </div>
  );
}

type StandardizedSchedule = {
  key: string;
  name: string;
  startTime: LocalDateTimeStr;
} & (
  | { kind: "draftSchedule"; draftScheduleId: string }
  | { kind: "schedule"; scheduleId: string; endTime: LocalDateTimeStr }
);
function standardizeSchedule(
  schedule: ScheduleSummary | DraftScheduleSummary,
): StandardizedSchedule {
  if ("scheduleId" in schedule) {
    const start = new Date(schedule.startTime);
    console.log("start", start);
    const endTime = new Date(
      start.getTime() + schedule.cachedDurationSec * 1000, // ミリ秒換算
    ).toISOString() as UtcString;
    console.log("endTime", endTime);
    return {
      key: schedule.scheduleId,
      name: schedule.name,
      startTime: toLocalDateTimeString(schedule.startTime),
      endTime: toLocalDateTimeString(endTime),
      scheduleId: schedule.scheduleId,
      kind: "schedule",
    };
  } else {
    return {
      key: schedule.draftScheduleId,
      draftScheduleId: schedule.draftScheduleId,
      name: schedule.name,
      startTime: toLocalDateTimeString(schedule.startTime),
      kind: "draftSchedule",
    };
  }
}

function ScheduleDrawerContent({
  deleteFn,
  schedule,
}: {
  deleteFn: () => Promise<void>;
  schedule: StandardizedSchedule;
}) {
  const { operationMutation } = useToDoRailway();

  return (
    <div className="flex flex-col gap-8 p-4">
      <div className="flex w-full flex-row items-center gap-4">
        <button
          className="w-3/4 rounded-md bg-sky-600 px-4 py-2 transition-all hover:bg-sky-500 not-disabled:hover:scale-105 active:scale-95 disabled:bg-mist-700 disabled:text-mist-400"
          disabled={schedule.kind === "draftSchedule"}
          onClick={() => {
            if (schedule.kind === "schedule") {
              operationMutation.mutate({
                kind: "initDispatchSession",
                schedule_id: schedule.scheduleId,
              });
            }
          }}
        >
          出発！
        </button>
        <button
          className="w-1/4 rounded-md bg-sky-600 px-4 py-2 transition-all hover:bg-sky-500 not-disabled:hover:scale-105 active:scale-95 disabled:bg-mist-700 disabled:text-mist-400"
          disabled={schedule.kind === "schedule"}
          onClick={() => {
            if (schedule.kind === "draftSchedule") {
              operationMutation.mutate({
                kind: "editDraftSchedule",
                draft_id: schedule.draftScheduleId,
              });
            }
          }}
        >
          編集
        </button>
      </div>
      <AnimatePresence mode="wait">
        <motion.div
          key={schedule.key}
          initial={{ opacity: 0, y: -10 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: 10 }}
        ></motion.div>
      </AnimatePresence>
      <div className="flex w-full flex-row items-center justify-end gap-4">
        <button
          className="w-1/4 rounded-md bg-red-500/30 px-4 py-2 font-bold text-red-500 transition-all hover:bg-red-500/20 not-disabled:hover:scale-105 active:scale-95 disabled:bg-mist-700 disabled:text-mist-400"
          disabled={schedule.kind === "schedule"}
          onClick={async () => {
            await deleteFn();
          }}
        >
          削除
        </button>
      </div>
    </div>
  );
}
