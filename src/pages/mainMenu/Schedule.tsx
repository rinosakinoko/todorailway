import { t } from "i18next";
import {
  OperationMutation,
  useToDoRailway,
} from "../../backend/useToDoRailway";
import { useDraftScheduleList, useScheduleList } from "../../backend";
import { AnimatePresence, motion } from "motion/react";
import { DrawerControls, PageWithDrawer } from "./PageWithDrawer";

import { useState } from "react";

export function Schedule({ mutation }: { mutation: OperationMutation }) {
  return (
    <PageWithDrawer>
      {(ctrls) => (
        <ScheduleListDisplay mutation={mutation} drawerControls={ctrls} />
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
    <>
      <article className="flex flex-col items-center justify-center p-8">
        <h2 className="sr-only">{t("mainMenu.schedule.pageTitle")}</h2>
        <ul className="flex w-full flex-col items-center gap-8">
          <AnimatePresence>
            {list.schedules
              .sort(
                (a, b) =>
                  new Date(a.startTime).getTime() -
                  new Date(b.startTime).getTime(),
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
                    <div className="flex flex-col items-start">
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
      </article>
    </>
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
