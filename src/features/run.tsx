import { JSX, useState } from "react";
import { Utc } from "../utc";
import { Dispatcher } from "../api/staffService";

const [scheduleDisplay, setScheduleDisplay] = useState<JSX.Element>();

const fetchMock = async () => {
  const fetchedResult = await Dispatcher.fetchScheduleForToday(
    Utc.nowISOString(),
  );

  if (fetchedResult.status === "success") {
    const display = (
      <ul>
        <li>schedule name: {fetchedResult.data.name}</li>
        <li>
          paths:
          <ul>
            {fetchedResult.data.trainPaths.map((path) => (
              <li key={path.id}>{path.name}</li>
            ))}
          </ul>
        </li>
      </ul>
    );
    setScheduleDisplay(display);
    return;
  } else if (fetchedResult.status === "coreError") {
    const display = (
      <div>
        <p>データの取得に失敗しました</p>
        <p>{fetchedResult.error.todorailway_core_error_type}</p>
        <p>{fetchedResult.error.code}</p>
      </div>
    );
    setScheduleDisplay(display);
    return;
  }
};
