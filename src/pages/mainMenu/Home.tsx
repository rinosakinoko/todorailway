import { t } from "i18next";
import { OperationMutation } from "../../backend/useToDoRailway";

import { useScheduleList } from "../../backend";

export function Home({ mutation }: { mutation: OperationMutation }) {
  return (
    <>
      <button
        onClick={() => {
          mutation.mutate({
            kind: "initDispatchSessionNextAvailable",
          });
        }}
      >
        {t("mainMenu.initDispatchSessionNextAvailable")}
      </button>
      <ScheduleListDisplay />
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
