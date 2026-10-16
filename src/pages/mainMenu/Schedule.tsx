import { t } from "i18next";
import {
  OperationMutation,
  useToDoRailway,
} from "../../backend/useToDoRailway";
import { useDraftScheduleList, useScheduleList } from "../../backend";
import { AnimatePresence, motion } from "motion/react";
import { DrawerControls, PageWithDrawer } from "./PageWithDrawer";

import { useState } from "react";
import { nowISOString } from "../../utils/time";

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
  const [isOpen, setIsOpen] = useState(false);
  const [newScheduleInfo, setNewScheduleInfo] = useState({
    name: "",
    startDate: "",
    startTime: "",
  });
  return (
    <div className="flex w-full flex-col items-center justify-center">
      <AnimatePresence>
        {isOpen || (
          <motion.button
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            className="flex w-full max-w-120 flex-row items-end justify-between rounded-md border-2 border-dashed border-mist-800 bg-mist-800 p-4 transition-all hover:scale-105 hover:bg-mist-700 active:scale-95"
            onClick={() => setIsOpen(!isOpen)}
          >
            新規作成
          </motion.button>
        )}
        {isOpen && (
          <motion.div
            initial={{ opacity: 0, y: -20, height: 0 }}
            animate={{ opacity: 1, y: 0, height: "auto" }}
            exit={{ opacity: 0, y: -20, height: 0 }}
            className="flex w-full max-w-120 flex-col gap-12 rounded-md bg-mist-800 p-4"
          >
            <div className="flex w-full flex-col gap-8">
              <div className="flex flex-col gap-2">
                <label htmlFor="name">名前</label>
                <input
                  id="name"
                  type="text"
                  value={newScheduleInfo.name}
                  onChange={(e) =>
                    setNewScheduleInfo({
                      ...newScheduleInfo,
                      name: e.target.value,
                    })
                  }
                />
              </div>
              <div className="flex flex-col gap-2">
                <label htmlFor="startDate">実行日</label>
                <input
                  id="startDate"
                  type="text"
                  value={newScheduleInfo.startDate}
                  onChange={(e) =>
                    setNewScheduleInfo({
                      ...newScheduleInfo,
                      startDate: e.target.value,
                    })
                  }
                />
              </div>
              <div className="flex flex-col gap-2">
                <label htmlFor="startTime">開始時間</label>
                <input
                  id="startTime"
                  type="text"
                  value={newScheduleInfo.startTime}
                  onChange={(e) =>
                    setNewScheduleInfo({
                      ...newScheduleInfo,
                      startTime: e.target.value,
                    })
                  }
                />
              </div>
            </div>

            <div className="flex flex-row items-center justify-between">
              <button onClick={() => setIsOpen(false)}>キャンセル</button>
              <button
                onClick={() =>
                  mutation.mutate({
                    kind: "editNewSchedule",
                    name: newScheduleInfo.name,
                    start_time: nowISOString(),
                  })
                }
              >
                作成
              </button>
            </div>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
