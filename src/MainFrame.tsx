import { Dispatch, JSX, SetStateAction, useState } from "react";
import { HomeDisplay } from "./displays/Home/Display";
import { RunDisplay } from "./displays/Run/Display";
import useDatabaseInitInfo from "./logic/useDatabaseInitInfo/useDatabaseInitInfo";

type DisplayType = "home" | "run";
type DisplayComponents = Record<DisplayType, JSX.Element>;
const displayComponents: DisplayComponents = {
  home: <HomeDisplay />,
  run: <RunDisplay />,
};

export default function MainFrame() {
  const [currentDisplay, setCurrentDisplay] = useState<JSX.Element>(
    displayComponents.home,
  );

  const [dbReady, dbError] = useDatabaseInitInfo();
  if (dbError)
    return (
      <main>
        <p>Error initializing database</p>
        <pre>{dbError}</pre>
      </main>
    );

  if (!dbReady)
    return (
      <main>
        <p>Initializing database...</p>
      </main>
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
