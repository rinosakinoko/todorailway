import { Dispatch, JSX, SetStateAction, useState } from "react";
import { HomeDisplay } from "./Home/Display";
import { RunDisplay } from "./Run/Display";
import useDatabaseInitInfo from "../logic/useDatabaseInitInfo/useDatabaseInitInfo";

type DisplayType = "home" | "run" | "edit" | "settings";
type DisplayComponents = Record<DisplayType, JSX.Element>;

export default function Display() {
  const displayComponents: DisplayComponents = {
    home: <HomeDisplay />,
    run: <RunDisplay />,
    edit: <p>Not implemented</p>,
    settings: <p>Not implemented</p>,
  };

  const [currentDisplay, setCurrentDisplay] = useState<JSX.Element>(
    displayComponents.home,
  );
  const backToHome = () => setCurrentDisplay(displayComponents.home);

  const { isReady, isFailed, errorMessage, isLoading } = useDatabaseInitInfo();
  if (isFailed) {
    return (
      <main>
        <p>Error initializing database</p>
        <p>{errorMessage}</p>
      </main>
    );
  }

  if (!isReady)
    return (
      <>
        <main>
          <p>{isLoading ? "Initializing database..." : "Database not ready"}</p>
        </main>
      </>
    );

  return (
    <main className="container">
      <DisplayToggleButtons
        displays={displayComponents}
        displaySetter={setCurrentDisplay}
      />
      <div>{currentDisplay}</div>
    </main>
  );
}

function DisplayToggleButtons({
  displays,
  displaySetter,
}: {
  displays: DisplayComponents;
  displaySetter: Dispatch<SetStateAction<JSX.Element>>;
}) {
  return (
    <>
      {Object.keys(displays).map((displayType) => (
        <button
          key={displayType}
          type="button"
          onClick={() => displaySetter(displays[displayType as DisplayType])}
        >
          {displayType}
        </button>
      ))}
    </>
  );
}
