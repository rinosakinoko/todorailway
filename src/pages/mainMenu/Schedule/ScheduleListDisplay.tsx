import { AnimatePresence, motion } from "motion/react";
import { DrawerControls } from "../../../components/PageWithDrawer";
import { useToDoRailway } from "../../../backend/useToDoRailway";
import {
  DraftScheduleList,
  DraftScheduleSummary,
  ScheduleList,
  ScheduleSummary,
  UtcString,
} from "../../../bindings/contracts";
import {
  deriveRelativeDateString,
  LocalDateStrToDisplayString,
  LocalDateTimeStr,
  relativeDateStringToDisplayString,
  secToMin,
  splitLocalDateTime,
  toLocalDateTimeString,
  useNow,
} from "../../../utils/time";
import { Play } from "lucide-react";
import { TrainType } from "../../../bindings/type";
import {
  adjustedTrainTypeForDisplay,
  deriveTrainTypeColor,
} from "../../../utils/trainTypes";
import {
  useDraftScheduleView,
  useScheduleView,
} from "../../../backend/fetchData";

export function ScheduleListDisplay({
  drawerControls: { closeDrawer, openDrawer, id: drawerOwnerId, isOpen },
  draftList,
  list,
  refetch,
}: {
  drawerControls: DrawerControls;
  list: ScheduleList;
  draftList: DraftScheduleList;
  refetch: () => Promise<void>;
}) {
  const { mutTodorailwayDatabase } = useToDoRailway();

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
                key={schedule.key}
                schedule={schedule}
                selectedScheduleId={drawerOwnerId}
                drawerIsOpen={isOpen}
                onClick={() => {
                  openDrawer(
                    schedule.key,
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
                    {relativeDateStringToDisplayString(
                      deriveRelativeDateString(
                        splitLocalDateTime(schedule.startTime)[0],
                      ),
                    )}
                  </span>
                )}
                <span className="text-mist-400">
                  {LocalDateStrToDisplayString(
                    splitLocalDateTime(schedule.startTime)[0],
                  )}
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
  const delay = now.getTime() - new Date(schedule.startTime).getTime();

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

    const endTime = new Date(
      start.getTime() + schedule.cachedDurationSec * 1000, // ミリ秒換算
    ).toISOString() as UtcString;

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
        {schedule.kind === "draftSchedule" ? (
          <motion.div
            key={schedule.key}
            initial={{ opacity: 0, y: -10 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 10 }}
          >
            <DraftScheduleDetail schedule={schedule} />
          </motion.div>
        ) : (
          <motion.div
            key={schedule.key}
            initial={{ opacity: 0, y: -10 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 10 }}
          >
            <ScheduleDetail schedule={schedule} />
          </motion.div>
        )}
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

function ScheduleDetail({
  schedule,
}: {
  schedule: StandardizedSchedule & { kind: "schedule" };
}) {
  const { item } = useScheduleView(schedule.scheduleId);
  if (item === "loading") return <p>Loading...</p>;
  if (item === "error") return <p>Error loading data.</p>;
  const paths = item.trainPaths.map((p) => {
    return {
      trainType: p.trainType,
      name: p.name,
    };
  });

  return <PathList paths={{ paths }} />;
}

function DraftScheduleDetail({
  schedule,
}: {
  schedule: StandardizedSchedule & { kind: "draftSchedule" };
}) {
  const { item } = useDraftScheduleView(schedule.draftScheduleId);
  if (item === "loading") return <p>Loading...</p>;
  if (item === "error") return <p>Error loading data.</p>;
  const paths = item.trainPaths
    .filter((p) => p.kind !== "spaceTime")
    .map((p) => {
      return {
        trainType: p.view.trainType,
        name: p.view.name,
      };
    });

  return <PathList paths={{ paths }} />;
}

type StanderdizedScheduleDetail = {
  paths: {
    trainType: TrainType;
    name: string;
  }[];
};

function PathList({ paths }: { paths: StanderdizedScheduleDetail }) {
  return (
    <div className={`flex w-full flex-col rounded-md bg-black p-4`}>
      {paths.paths.map((path, index) => (
        <div
          key={index}
          className={`flex w-full flex-row items-center justify-between gap-2 border-b-2 border-mist-700 py-4 last:border-b-0`}
        >
          <div className="flex w-full flex-row items-center justify-start gap-2">
            <div className="flex w-full flex-row items-center justify-start gap-4">
              <p
                className={`${deriveTrainTypeColor(path.trainType)} w-full max-w-20 rounded-sm px-2 py-0.5 font-bold`}
              >
                {adjustedTrainTypeForDisplay(path.trainType)}
              </p>
              <h3 className="line-clamp-1 w-full text-xl font-bold text-ellipsis whitespace-nowrap">
                {path.name}
              </h3>
            </div>
          </div>
        </div>
      ))}
    </div>
  );
}
