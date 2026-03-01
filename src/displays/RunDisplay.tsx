import { JSX, useState } from "react";
import { TodorailwayHandler } from "../api/todorailwayBackend";

export function RunDisplay() {
  const [activePathInfo, setActivePathInfo] = useState<JSX.Element>(
    <div>
      <p>No active path</p>
    </div>,
  );
  return (
    <div>
      <h1>Run Display</h1>
      <button type="button" onClick={() => initSchedule(setActivePathInfo)}>
        Init
      </button>
      <button type="button">Start/End</button>
      <button type="button">Show</button>
      <div>
        <h2>Train Information</h2>
        {activePathInfo}
      </div>
    </div>
  );
}

async function initSchedule(
  setActivePathInfo: (pathInfo: JSX.Element) => void,
) {
  const backend = TodorailwayHandler.getInstance().backend;
  await backend.initScheduleForNow();
  backend.getActivePath().then((path) => {
    setActivePathInfo(
      <ul>
        <li>{path?.name}</li>
        <li>{path?.trainType}</li>
      </ul>,
    );
  });
  backend.getActiveElement().then((element) => {
    setActivePathInfo(
      <ul>
        <li>{element?.name}</li>
      </ul>,
    );
  });
}
