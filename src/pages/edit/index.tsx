import { useEffect } from "react";
import { EditMutation } from "../../backend/useToDoRailway";
import { EditSessionInfo } from "../../bindings/contracts";
import Schedule from "./schedule";
import TemplateSchedule from "./template_schedule";
import TemplateTrainPath from "./template_train_paths";
import { setEditSessionInfo } from "./editInfoStore";

export default function Edit({
  sessionInfo,
  mutation,
}: {
  sessionInfo: EditSessionInfo;
  mutation: EditMutation;
}) {
  useEffect(() => {
    setEditSessionInfo(sessionInfo);
  }, [sessionInfo]);

  return (
    <>
      {sessionInfo.editTarget === "schedule" && (
        <Schedule mutation={mutation} />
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

export type ScheduleEditView = Extract<
  EditSessionInfo,
  { editTarget: "schedule" }
>;
export type TemplateScheduleEditView = Extract<
  EditSessionInfo,
  { editTarget: "templateSchedule" }
>;
export type TemplateTrainPathEditView = Extract<
  EditSessionInfo,
  { editTarget: "templateTrainPath" }
>;
