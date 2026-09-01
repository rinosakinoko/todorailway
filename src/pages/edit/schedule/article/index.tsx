import React from "react";
import { TasksList } from "./task";
import { TrainPathOrSpaceTimeList } from "./trainPathOrSpaceTime";
import GlassCard from "../../../../components/GlassCard";

const ScheduleArticle = React.memo(() => {
  return (
    <article className="flex flex-col gap-4 p-1 pb-10">
      <TrainPathOrSpaceTimeList />
      <GlassCard radius={20}>
        <TasksList />
      </GlassCard>
    </article>
  );
});

export default ScheduleArticle;
