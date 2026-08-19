import { useTranslation } from "react-i18next";
import { useToDoRailway } from "../backend/useToDoRailway";
import Dispatch from "./dispatch";
import Edit from "./edit";
import MainMenu from "./mainMenu";
import { useEffect } from "react";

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
        Free SVG Background by{" "}
        <a target="_blank" href="https://bgjar.com">
          BGJar
        </a>
        <button onClick={toggleLanguage}>
          {i18n.language === "ja" ? "Switch to dev" : "Switch to ja"}
        </button>
      </header>
      <main className="container">
        {opInfo.sessionInfo.status === "notInitialized" && (
          <MainMenu info={opInfo} mutation={operationMutation} />
        )}
        {opInfo.sessionInfo.status === "dispatch" && (
          <Dispatch
            sessionInfo={opInfo.sessionInfo.details}
            mutation={dispatchMutation}
          />
        )}
        {opInfo.sessionInfo.status === "edit" && (
          <Edit
            sessionInfo={opInfo.sessionInfo.details}
            mutation={editMutation}
          />
        )}
      </main>
    </>
  );
}
