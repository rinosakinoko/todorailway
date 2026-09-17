import { t } from "i18next";
import { OperationMutation } from "../../backend/useToDoRailway";
import { nowISOString } from "../../utils/time";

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
    </>
  );
}
