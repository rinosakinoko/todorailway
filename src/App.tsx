import { JSX, useState } from "react";
import "./App.css";
import { Dispatcher } from "./api/staffService";
import { Utc } from "./utc";
function App() {
  return (
    <main className="container">
      <div className="row">
        <button type="button" onClick={fetchMock}>
          Fetch mock
        </button>
      </div>
      <div>{scheduleDisplay}</div>
    </main>
  );
}

export default App;
