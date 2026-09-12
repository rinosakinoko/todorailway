import { OperationInfo } from "../../bindings/contracts";
import { OperationMutation } from "../../backend/useToDoRailway";
import { nowISOString } from "../../utils/time";
import { t } from "i18next";

export default function MainMenu({
  info,
  mutation,
}: {
  info: OperationInfo;
  mutation: OperationMutation;
}) {
  return (
    <>
      {info.sessionInfo.status}
      {mutation.isPaused}
      <button
        onClick={() => {
          mutation.mutate({
            kind: "initDispatchSessionNextAvailable",
          });
        }}
      >
        {t("mainMenu.initDispatchSessionNextAvailable")}
      </button>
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
      <button
        onClick={() => {
          mutation.mutate({
            kind: "editNewTemplateTrainPath",
            name: "New Template Train Path",
            train_type: "local",
          });
        }}
      >
        {t("mainMenu.editNewTemplateTrainPath")}
      </button>
    </>
  );
}
