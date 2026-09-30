import { DispatcherView, DispatchSessionInfo } from "../../bindings/contracts";
import { DispatchMutation } from "../../backend/useToDoRailway";
import Running from "./Running";
import Finished from "./Finished";
import BeforeDeparture from "./BeforeDepature";
import { t } from "i18next";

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
    <article className="flex h-full flex-col items-center justify-center gap-5 *:h-full *:w-full">
      <h1 className="sr-only">{t("dispatch.pageTitle")}</h1>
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
    </article>
  );
}

export type BeforeDepartureView = Extract<
  DispatcherView,
  { status: "beforeDeparture" }
>;
export type RunningView = Extract<DispatcherView, { status: "running" }>;
export type FinishedView = Extract<DispatcherView, { status: "finished" }>;
export type AvailableCommands = DispatchSessionInfo["availableCommands"];
