import React from "react";
import { TasksList } from "./task";
import { TrainPathOrSpaceTimeList } from "./trainPathOrSpaceTime";

const ScheduleArticle = React.memo(() => {
  return (
    <article className="flex flex-col gap-4">
      <TrainPathOrSpaceTimeList />
      <div className="flex flex-col items-center gap-2 rounded-xl border-2 border-gray-600 p-3">
        <TasksList />
      </div>
    </article>
  );
});

export default ScheduleArticle;
