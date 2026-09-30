import { useTranslation } from "react-i18next";
import { useToDoRailway } from "../backend/useToDoRailway";
import Dispatch from "./dispatch";
import Edit from "./edit";
import MainMenu from "./mainMenu";
import { useEffect } from "react";
import { AnimatePresence, motion } from "motion/react";
import { TermsAgreement } from "./TermsAgreement";

export default function Pages() {
  const {
    opInfo,
    operationMutation,
    dispatchMutation,
    editMutation,
    isLoading,
    fetchOpInfoFailed,
    opInfoFetchError,
  } = useToDoRailway();
  const { t } = useTranslation();

  useEffect(() => {
    if (isLoading) {
      document.body.style.cursor = "wait";
    } else {
      document.body.style.cursor = "default";
    }
  }, [isLoading]);

  const mainPageAnimationProps = {
    initial: { opacity: 0, x: -40 },
    animate: { opacity: 1, x: 0 },
    exit: { opacity: 0, x: -40 },
    transition: { duration: 0.2 },
  };
  const pageAnimationProps = {
    initial: { opacity: 0, x: 40 },
    animate: { opacity: 1, x: 0 },
    exit: { opacity: 0, x: 40 },
    transition: { duration: 0.2 },
  };

  if (fetchOpInfoFailed)
    return (
      <p style={{ color: "red" }}>
        Error: {opInfoFetchError ? opInfoFetchError.message : "Unknown"}
      </p>
    );
  if (isLoading || !opInfo) return <p>{t("loading")}</p>;
  return (
    <>
      <main>
        <TermsAgreement />
        <AnimatePresence mode="wait">
          {opInfo.sessionInfo.status === "notInitialized" && (
            <motion.div key={"notInitialized"} {...mainPageAnimationProps}>
              <MainMenu mutation={operationMutation} />
            </motion.div>
          )}
          {opInfo.sessionInfo.status === "dispatch" && (
            <motion.div key={"dispatch"} {...pageAnimationProps}>
              <Dispatch
                sessionInfo={opInfo.sessionInfo.details}
                mutation={dispatchMutation}
              />
            </motion.div>
          )}
          {opInfo.sessionInfo.status === "edit" && (
            <motion.div key={"edit"} {...pageAnimationProps}>
              <Edit
                sessionInfo={opInfo.sessionInfo.details}
                mutation={editMutation}
              />
            </motion.div>
          )}
        </AnimatePresence>
      </main>
    </>
  );
}
