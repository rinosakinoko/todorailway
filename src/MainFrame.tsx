import { Dispatch, JSX, SetStateAction, useState } from "react";
import { HomeDisplay } from "./displays/Home/Display";
import { RunDisplay } from "./displays/Run/Display";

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
