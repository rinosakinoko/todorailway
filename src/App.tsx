import { useState } from "react";
import "./App.css";
import { Dispatcher } from "./services/api/staffService";
import { RawSchedule } from "./bindings/raw";
function App() {
  // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

  const [schedule, setSchedule] = useState<RawSchedule>();

  const fetchMock = async () => {
    setSchedule(await Dispatcher.fetchScheduleForToday("2026-02-04T08:00:00Z"));
    console.log(schedule);
  };

  return (
    <main className="container">
      <h1>Welcome to Tauri + React</h1>

      <div className="row">
        <button type="button" onClick={fetchMock}>
          Fetch mock
        </button>
        <ul>
          <li>schedule name: {schedule?.name}</li>
          <li>
            paths:
            <ul>
              {schedule?.trainPaths.map((path) => (
                <li key={path.id}>{path.name}</li>
              ))}
            </ul>
          </li>
        </ul>
      </div>
    </main>
  );
}

export default App;
