import React from "react";
import { TasksList } from "./task";
import { TrainPathOrSpaceTimeList } from "./trainPathOrSpaceTime";

const ScheduleArticle = React.memo(() => {
  return (
    <article className="flex flex-col gap-4">
      <TrainPathOrSpaceTimeList />
      <TasksList />
    </article>
  );
});

export default ScheduleArticle;
