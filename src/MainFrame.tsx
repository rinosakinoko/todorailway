import { JSX, useState } from "react";
import "./App.css";
import { HomeDisplay } from "./displays/HomeDisplay";
import { RunDisplay } from "./displays/RunDisplay";

type DisplayType = "home" | "run";
type DisplayComponents = Record<DisplayType, JSX.Element>;
const displayComponents: DisplayComponents = {
  home: <HomeDisplay />,
  run: <RunDisplay />,
};

function MainFrame() {
  const [currentDisplay, setCurrentDisplay] = useState<JSX.Element>(
    displayComponents.home,
  );
  return (
    <main className="container">
      <button
        type="button"
        onClick={() => setCurrentDisplay(displayComponents.home)}
      >
        home
      </button>
      <button
        type="button"
        onClick={() => setCurrentDisplay(displayComponents.run)}
      >
        run
      </button>
      <div>{currentDisplay}</div>
    </main>
  );
}

export default MainFrame;
