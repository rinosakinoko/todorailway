import { useToDoRailway } from "../backend/useToDoRailway";
import Dispatch from "./dispatch";
import Edit from "./edit";
import MainMenu from "./mainMenu";

export default function Pages() {
  const {
    opInfo,
    operationMutation,
    dispatchMutation,
    editMutation,
    isLoading,
    isError,
    error,
  } = useToDoRailway();

  if (isLoading || !opInfo) return <p>Loading...</p>;
  if (isError)
    // todo: errorの処理は各ページコンポーネントにまかせるよう変更すべし。
    return (
      <p style={{ color: "red" }}>Error: {error ? error.message : "Unknown"}</p>
    );

  return (
    <main className="container">
      Free SVG Background by{" "}
      <a target="_blank" href="https://bgjar.com">
        BGJar
      </a>
      {(() => {
        switch (opInfo.sessionInfo.status) {
          case "dispatch":
            return (
              <Dispatch
                sessionInfo={opInfo.sessionInfo.detail}
                mutation={dispatchMutation}
              />
            );
          case "edit":
            return (
              <Edit
                sessionInfo={opInfo.sessionInfo.detail}
                mutation={editMutation}
              />
            );
          default:
            return <MainMenu info={opInfo} mutation={operationMutation} />;
        }
      })()}
    </main>
  );
}
