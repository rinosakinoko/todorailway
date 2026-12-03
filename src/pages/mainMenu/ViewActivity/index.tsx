import { useState } from "react";
import { useExecutionMetaVec } from "../../../backend/fetchData";

export function ViewActivity() {
  // useStateで固定
  const [todayISOString] = useState(new Date().toISOString());

  const { item: executionMetaVec } = useExecutionMetaVec(
    new Date(1).toISOString(),
    todayISOString,
  );

  if (executionMetaVec === "loading") return <p>Loading...</p>;
  if (executionMetaVec === "error")
    return <p>Error loading execution meta data.</p>;

  console.log("executionMetaVec:", executionMetaVec);
  return (
    <div>
      <p>View Activity</p>
      {executionMetaVec.length === 0 ? <p>No activity to display.</p> : null}
      {executionMetaVec.map((meta) => (
        <p key={meta[0].executionId}>
          {`${meta[0].startedUnixMs}-${meta[0].finishedUnixMs}`}
        </p>
      ))}
    </div>
  );
}
