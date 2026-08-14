import { TemplateTrainPathEditView } from "..";
import { EditMutation } from "../../../backend/useToDoRailway";
import TrainRouteTimeline, {
  TrainRouteTimeline2,
  TrainRouteTimeline3,
} from "./tl";

export default function TemplateTrainPath({
  mutation,
}: {
  view: TemplateTrainPathEditView;
  mutation: EditMutation;
}) {
  return (
    <>
      <p>やっっほう</p>
      <button
        onClick={() => {
          mutation.mutate({ kind: "close" });
        }}
      >
        Close
      </button>
      <div>
        <TrainRouteTimeline />
        <TrainRouteTimeline2 />
        <TrainRouteTimeline3 />
      </div>
    </>
  );
}
