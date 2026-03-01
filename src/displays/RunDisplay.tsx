import { JSX, useState } from "react";
import { TodorailwayHandler } from "../api/todorailwayBackend";

export function RunDisplay() {
  const [activeTrainInfo, setActiveTrainInfo] = useState<JSX.Element>(
    <div>
      <p>No active path</p>
    </div>,
  );
  return (
    <div>
      <h1>Run Display</h1>
      <button type="button" onClick={() => initSchedule()}>
        Init
      </button>
      <button type="button">Start/End</button>
      <button type="button" onClick={() => showTrainInfo(setActiveTrainInfo)}>
        Show
      </button>
      <button type="button" onClick={() => killDispatcher()}>
        Kill
      </button>
      <div>
        <h2>Train Information</h2>
        {activeTrainInfo}
      </div>
    </div>
  );
}

async function initSchedule() {
  const backend = TodorailwayHandler.getInstance().backend;
  await backend.initScheduleForNow();
}

async function showTrainInfo(
  setActiveTrainInfo: (trainInfo: JSX.Element) => void,
) {
  const backend = TodorailwayHandler.getInstance().backend;
  const activeSchedule = await backend.getActiveSchedule();
  const activePath = await backend.getActivePath();
  const activeElement = await backend.getActiveElement();

  setActiveTrainInfo(
    <div>
      <h3>Active Train Information</h3>
      <h4>Schedule</h4>
      {activeSchedule ? (
        <div>
          <p>Schedule: {activeSchedule.name}</p>
          <p>
            Paths:
            {activeSchedule.trainPaths.map((path) => path.name).join(", ")}
          </p>
        </div>
      ) : (
        <p>No active schedule</p>
      )}
      <h4>Path</h4>
      {activePath ? (
        <div>
          <p>Path: {activePath.name}</p>
          <p>Type: {activePath.trainType}</p>
          <p>
            Elements:
            {activePath.timelineElements.map((elem) => elem.name).join(", ")}
          </p>
        </div>
      ) : (
        <p>No active path</p>
      )}
      <h4>Element</h4>
      {activeElement ? (
        <div>
          <p>Element: {activeElement.name}</p>
        </div>
      ) : (
        <div>
          <p>No active element</p>
        </div>
      )}
    </div>,
  );
}
async function killDispatcher() {
  const backend = TodorailwayHandler.getInstance().backend;
  await backend.killDispatcher();
}
