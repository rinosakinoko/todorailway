import { t } from "i18next";
import { OperationMutation } from "../../backend/useToDoRailway";
import { nowISOString } from "../../utils/time";
import { useDraftScheduleList, useScheduleList } from "../../backend";

export function Schedule({ mutation }: { mutation: OperationMutation }) {
  return (
    <>
      <button
        onClick={() => {
          mutation.mutate({
            kind: "editNewSchedule",
            start_time: nowISOString(), // todo: 開始時刻を入力するように変更してね
            name: "New Schedule",
          });
        }}
      >
        {t("mainMenu.editNewSchedule")}
      </button>
      <ScheduleListDisplay />
      <DraftScheduleListDisplay />
    </>
  );
}

function ScheduleListDisplay() {
  const { list } = useScheduleList();

  if (list === "loading") return <p>Loading...</p>;
  if (list === "error") return <p>Error loading schedule list.</p>;
  return (
    <div>
      <ul>
        {list.schedules.map((schedule) => (
          <li key={schedule.scheduleId}>
            {schedule.name} - {schedule.startTime}
          </li>
        ))}
      </ul>
    </div>
  );
}

function DraftScheduleListDisplay() {
  const { list } = useDraftScheduleList();
  if (list === "loading") return <p>Loading...</p>;
  if (list === "error") return <p>Error loading draft schedule list.</p>;
  return (
    <div>
      <ul>
        {list.draftSchedules.map((schedule) => (
          <li key={schedule.draftScheduleId}>
            {schedule.name} - {schedule.startTime}
          </li>
        ))}
      </ul>
    </div>
  );
}
