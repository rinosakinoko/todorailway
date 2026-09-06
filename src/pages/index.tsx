import { useTranslation } from "react-i18next";
import { useToDoRailway } from "../backend/useToDoRailway";
import Dispatch from "./dispatch";
import Edit from "./edit";
import MainMenu from "./mainMenu";
import { useEffect } from "react";
import { AnimatePresence, motion } from "motion/react";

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
  const { t, i18n } = useTranslation();

  const toggleLanguage = () => {
    const newLang = i18n.language === "ja" ? "dev" : "ja";
    i18n.changeLanguage(newLang);
  };

  useEffect(() => {
    if (isLoading) {
      document.body.style.cursor = "wait";
    } else {
      document.body.style.cursor = "default";
    }
  }, [isLoading]);

  const pageAnimationProps = {
    initial: { opacity: 0 },
    animate: { opacity: 1 },
    exit: { opacity: 0 },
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
      <header>
        <button onClick={toggleLanguage}>
          {i18n.language === "ja" ? "Switch to dev" : "Switch to ja"}
        </button>
      </header>
      <main>
        <AnimatePresence mode="wait">
          {opInfo.sessionInfo.status === "notInitialized" && (
            <motion.div key={"notInitialized"} {...pageAnimationProps}>
              <MainMenu info={opInfo} mutation={operationMutation} />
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
