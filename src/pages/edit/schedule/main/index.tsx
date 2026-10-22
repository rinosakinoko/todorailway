import React from "react";
import { DrawerControls } from "../../../../components/PageWithDrawer";
import { TrainPathOrSpaceTimeList } from "./TrainPathOrSpaceTime";
import { Task } from "./Task";
import { ScheduleEditPage } from "..";
import { AnimatePresence, motion } from "motion/react";

const ScheduleMainSection = React.memo(function ScheduleMainSection({
  drawerControls,
  page,
}: {
  drawerControls: DrawerControls;
  page: ScheduleEditPage;
}) {
  const style =
    "flex w-full max-w-300 flex-col items-start justify-center gap-4 md:flex-row";
  return (
    <section className="w-full">
      <AnimatePresence mode="wait">
        {page === "trainPathOrSpaceTime" && (
          <motion.div
            key={"trainPathOrSpaceTime"}
            initial={{ opacity: 0, x: -20 }}
            animate={{ opacity: 1, x: 0 }}
            exit={{ opacity: 0, x: -20 }}
            className={style}
          >
            <TrainPathOrSpaceTimeList drawerControls={drawerControls} />
          </motion.div>
        )}
        {page === "task" && (
          <motion.div
            key={"task"}
            initial={{ opacity: 0, x: 20 }}
            animate={{ opacity: 1, x: 0 }}
            exit={{ opacity: 0, x: 20 }}
            className={style}
          >
            <Task />
          </motion.div>
        )}
      </AnimatePresence>
    </section>
  );
});

export default ScheduleMainSection;
