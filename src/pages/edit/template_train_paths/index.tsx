import { TemplateTrainPathEditView } from "..";
import { EditMutation } from "../../../backend/useToDoRailway";
import TrainRouteTimeline, {
  TrainRouteTimeline2,
  TrainRouteTimeline3,
} from "./tl";

export default function TemplateTrainPath({}: {
  view: TemplateTrainPathEditView;
  mutation: EditMutation;
}) {
  return (
    <>
      <p>やっっほう</p>
      <button></button>
      <div>
        <TrainRouteTimeline />
        <TrainRouteTimeline2 />
        <TrainRouteTimeline3 />
      </div>
    </>
  );
}
