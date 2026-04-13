import {
  ActionCommandSpec,
  DispatcherInfo,
} from "../../../../bindings/contracts";

export default function Running({
  dispInfo,
  availableActions,
}: {
  dispInfo: DispatcherInfo & { status: "running" };
  availableActions: ActionCommandSpec[];
}) {
  return (
    <>
      <div>
        <p>{dispInfo.timelineElement.name}</p>
      </div>
      <div>
        <ul>
          {dispInfo.tasks.map((task) => (
            <li key={task.id}>{task.title}</li>
          ))}
        </ul>
      </div>
    </>
  );
}
