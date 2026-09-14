import { t } from "i18next";
import { AvailableCommands, FinishedView } from "..";
import { DispatchMutation } from "../../../backend/useToDoRailway";
import { FrameButton } from "../../../components/Button";

export default function Finished({
  mutation,
}: {
  view: FinishedView;
  availableCommands: AvailableCommands;
  mutation: DispatchMutation;
}) {
  return (
    <section className="after-departure-section">
      <FrameButton
        onClick={() => mutation.mutate({ kind: "terminate" })}
        color="white"
      >
        {t("dispatch.exit")}
      </FrameButton>
    </section>
  );
}
