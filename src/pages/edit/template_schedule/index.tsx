import { TemplateScheduleEditView } from "..";
import { EditMutation } from "../../../backend/useToDoRailway";

export default function TemplateSchedule({
  view: { view, available_commands, warnings },
  mutation,
}: {
  view: TemplateScheduleEditView;
  mutation: EditMutation;
}) {
  return (
    <>
      <h1>{view.name}</h1>
      <button
        onClick={() => {
          mutation.mutate({ kind: "close" });
        }}
      ></button>
      <p>やっっほう</p>

      <button></button>
    </>
  );
}
