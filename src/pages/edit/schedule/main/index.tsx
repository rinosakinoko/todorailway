import React from "react";
import { TasksList } from "./task";
import { TrainPathOrSpaceTimeList } from "./trainPathOrSpaceTime";

const ScheduleMain = React.memo(() => {
  return (
    <section className="flex w-full max-w-300 flex-col items-start justify-center gap-4 md:flex-row">
      <div className="w-full max-w-3/5">
        <TrainPathOrSpaceTimeList />
      </div>
      <div className="flex w-full max-w-2/5 flex-col items-center gap-2 rounded-xl border-2 border-gray-600 p-3">
        <TasksList />
      </div>
    </section>
  );
});

export default ScheduleMain;
