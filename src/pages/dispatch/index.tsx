import { DispatcherView, DispatchSessionInfo } from "../../bindings/contracts";
import { DispatchMutation } from "../../backend/useToDoRailway";
import Running from "./Running";
import Finished from "./Finished";
import BeforeDeparture from "./BeforeDepature";
import { t } from "i18next";
import { AnimatePresence, motion } from "framer-motion";

export default function Dispatch({
  sessionInfo,
  mutation,
}: {
  sessionInfo: DispatchSessionInfo;
  mutation: DispatchMutation;
}) {
  const availableCommands = sessionInfo.availableCommands;
  const dispatcherView = sessionInfo.dispatcherView;

  const sectionBaseStyle =
    "flex h-full flex-col items-center justify-center gap-5 *:h-full *:w-full ";
  return (
    <article className="max-h-screen min-h-screen w-screen min-w-screen overflow-hidden">
      <h1 className="sr-only">{t("dispatch.pageTitle")}</h1>

      <AnimatePresence mode="wait">
        {(() => {
          switch (dispatcherView.status) {
            case "beforeDeparture":
              return (
                <motion.div
                  initial={{ y: -20, scale: 1, opacity: 0 }}
                  animate={{ y: 0, scale: 1, opacity: 1 }}
                  exit={{ scale: 2, opacity: 0 }}
                  transition={{ duration: 0.5 }}
                  key={"beforeDeparture"}
                  className={sectionBaseStyle}
                >
                  <BeforeDeparture
                    view={dispatcherView}
                    availableCommands={availableCommands}
                    mutation={mutation}
                  />
                </motion.div>
              );
            case "running":
              return (
                <motion.div
                  initial={{ y: -20, opacity: 0 }}
                  animate={{ y: 0, opacity: 1 }}
                  exit={{ y: 20, opacity: 0 }}
                  key={"running"}
                  className={sectionBaseStyle}
                >
                  <Running
                    view={dispatcherView}
                    availableCommands={availableCommands}
                    mutation={mutation}
                  />
                </motion.div>
              );
            case "finished":
              return (
                <motion.div
                  initial={{ y: -20, opacity: 0 }}
                  animate={{ y: 0, opacity: 1 }}
                  exit={{ y: 20, opacity: 0 }}
                  key={"finished"}
                  className={sectionBaseStyle}
                >
                  <Finished
                    view={dispatcherView}
                    availableCommands={availableCommands}
                    mutation={mutation}
                  />
                </motion.div>
              );
          }
        })()}
      </AnimatePresence>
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
