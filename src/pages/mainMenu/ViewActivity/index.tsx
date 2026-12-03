import { useExecutionMetaVec } from "../../../backend/fetchData";

export function ViewActivity() {
  const { item: executionMetaVec } = useExecutionMetaVec(
    new Date(1).toISOString(),
    new Date(Number.MAX_SAFE_INTEGER).toISOString(),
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
