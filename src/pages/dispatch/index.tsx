import { DispatcherView, DispatchSessionInfo } from "../../bindings/contracts";
import { DispatchMutation } from "../../backend/useToDoRailway";
import BeforeDeparture from "./components/BeforeDeparture";
import Finished from "./components/Finished";
import Running from "./components/Running";

export default function Dispatch({
  sessionInfo,
  mutation,
}: {
  sessionInfo: DispatchSessionInfo;
  mutation: DispatchMutation;
}) {
  const availableCommands = sessionInfo.availableCommands;
  const dispatcherView = sessionInfo.dispatcherView;
  return (
    <>
      {(() => {
        switch (dispatcherView.status) {
          case "beforeDeparture":
            return (
              <BeforeDeparture
                view={dispatcherView}
                availableCommands={availableCommands}
                mutation={mutation}
              />
            );
          case "running":
            return (
              <Running
                view={dispatcherView}
                availableCommands={availableCommands}
                mutation={mutation}
              />
            );
          case "finished":
            return (
              <Finished
                view={dispatcherView}
                availableCommands={availableCommands}
                mutation={mutation}
              />
            );
        }
      })()}
    </>
  );
}

export type BeforeDepartureView = Extract<
  DispatcherView,
  { status: "beforeDeparture" }
>;
export type RunningView = Extract<DispatcherView, { status: "running" }>;
export type FinishedView = Extract<DispatcherView, { status: "finished" }>;
export type AvailableCommands = DispatchSessionInfo["availableCommands"];
