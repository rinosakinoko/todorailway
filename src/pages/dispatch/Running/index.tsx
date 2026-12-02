import { AvailableCommands, RunningView } from "..";
import { DispatchMutation } from "../../../backend/useToDoRailway";
import { DesktopRunningContents } from "./DesktopRunningContents";
import { MobileRunningContents } from "./MobileRunningContents";

export default function Running({
  view,
  availableCommands,
  mutation,
}: {
  view: RunningView;
  availableCommands: AvailableCommands;
  mutation: DispatchMutation;
}) {
  return (
    <section className="run-section flex h-auto max-h-full min-h-full flex-col overflow-hidden md:h-auto [@media(min-height:550px)]:h-dvh">
      <div className="flex h-full flex-col items-center md:hidden">
        <MobileRunningContents
          view={view}
          availableCommands={availableCommands}
          mutation={mutation}
        />
      </div>
      <div className="hidden h-full flex-col items-center md:flex">
        <DesktopRunningContents
          view={view}
          availableCommands={availableCommands}
          mutation={mutation}
        />
      </div>
    </section>
  );
}
