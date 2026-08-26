import { TasksList } from "./task";
import { TrainPathOrSpaceTimeList } from "./trainPathOrSpaceTime";

export default function ScheduleArticle() {
  return (
    <article className="flex flex-col gap-4">
      <TrainPathOrSpaceTimeList />
      <TasksList />
    </article>
  );
}
