import { EditMutation } from "../../backend/useToDoRailway";
import { EditSessionInfo } from "../../bindings/contracts";
import Schedule from "./schedule";
import TemplateSchedule from "./template_schedule";
import TemplateTrainPath from "./template_train_paths";

export default function Edit({
  sessionInfo,
  mutation,
}: {
  sessionInfo: EditSessionInfo;
  mutation: EditMutation;
}) {
  return (
    <>
      {(() => {
        switch (sessionInfo.edit_target) {
          case "schedule":
            return <Schedule view={sessionInfo} mutation={mutation} />;
          case "templateSchedule":
            return <TemplateSchedule view={sessionInfo} mutation={mutation} />;
          case "templateTrainPath":
            return <TemplateTrainPath view={sessionInfo} mutation={mutation} />;
        }
      })()}
    </>
  );
}

export type ScheduleEditView = Extract<
  EditSessionInfo,
  { edit_target: "schedule" }
>;
export type TemplateScheduleEditView = Extract<
  EditSessionInfo,
  { edit_target: "templateSchedule" }
>;
export type TemplateTrainPathEditView = Extract<
  EditSessionInfo,
  { edit_target: "templateTrainPath" }
>;
