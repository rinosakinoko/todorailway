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
      {sessionInfo.editTarget === "schedule" && (
        <Schedule view={sessionInfo} mutation={mutation} />
      )}
      {sessionInfo.editTarget === "templateSchedule" && (
        <TemplateSchedule view={sessionInfo} mutation={mutation} />
      )}
      {sessionInfo.editTarget === "templateTrainPath" && (
        <TemplateTrainPath view={sessionInfo} mutation={mutation} />
      )}
    </>
  );
}

export type ScheduleEditInfo = Extract<
  EditSessionInfo,
  { editTarget: "schedule" }
>;
export type TemplateScheduleEditInfo = Extract<
  EditSessionInfo,
  { editTarget: "templateSchedule" }
>;
export type TemplateTrainPathEditInfo = Extract<
  EditSessionInfo,
  { editTarget: "templateTrainPath" }
>;
