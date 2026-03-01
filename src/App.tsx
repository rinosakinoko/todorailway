import { JSX, useState } from "react";
import "./App.css";
import { HomeDisplay } from "./displays/HomeDisplay";
import { RunDisplay } from "./displays/RunDisplay";

type DisplayType = "home" | "run";
type DisplayComponents = Record<DisplayType, () => JSX.Element>;
const displayComponents: DisplayComponents = {
  home: HomeDisplay,
  run: RunDisplay,
};

function App() {
  const [currentDisplay, setCurrentDisplay] = useState<DisplayType>("run");
  return (
    <main className="container">
      <button type="button" onClick={() => setCurrentDisplay("home")}>
        home
      </button>
      <button type="button" onClick={() => setCurrentDisplay("run")}>
        run
      </button>
      <div>{displayComponents[currentDisplay]()}</div>
    </main>
  );
}

export default App;
