import { useQuery } from "@tanstack/react-query";
import { TodorailwayHandler } from "../api/todorailwayBackend";
import { ActionCommandSpec, ActionKind } from "../bindings/contracts";

export function RunDisplay() {
  const { isPending, isError, data, error } = useQuery({
    queryKey: ["operationInfo"],
    queryFn: fetchOperationInfo,
  });
  return (
    <div>
      <h1>Run Display</h1>
      {isPending && <p>Loading...</p>}
      {isError && <p>Error: {error.message}</p>}
      {data && <p>{JSON.stringify(data)}</p>}
      {data && availableActionsToButtons(data.availableActions)}
    </div>
  );
}

const fetchOperationInfo = async () => {
  return await TodorailwayHandler.getInstance().backend.get_operation_info();
};

const availableActionsToButtons = (availableActions: ActionCommandSpec[]) => {
  return availableActions.map((spec) => (
    <button key={spec.kind} onClick={() => handleAction(spec.kind)}>
      {spec.kind}
    </button>
  ));
};

const handleAction = async (action: ActionKind) => {
  let action_from_form =
    TodorailwayHandler.getInstance().backend.action_from_form;

  switch (action) {
    case "initFromNow":
      return await action_from_form({
        type: "initFromNow",
        now: new Date().toISOString(),
      });

    case "kill":
      return await action_from_form({ type: "kill" });
    case "start":
      return await action_from_form({
        type: "start",
        now: new Date().toISOString(),
      });

    case "next":
      return await action_from_form({
        type: "next",
        now: new Date().toISOString(),
      });

    case "end":
      return await action_from_form({
        type: "end",
        now: new Date().toISOString(),
      });
    case "completeTask":
      return await action_from_form({
        type: "completeTask",
        task_id: "example_task_id",
        now: new Date().toISOString(),
      });
    case "requestReplan":
      return await action_from_form({
        type: "requestReplan",
        reason: "ユーザーのリクエスト",
        now: new Date().toISOString(),
      });

    case "applyReplan":
      return await action_from_form({
        type: "applyReplan",
        now: new Date().toISOString(),
      });

    case "declineReplan":
      return await action_from_form({
        type: "declineReplan",
        reason: "ユーザーのリクエストを拒否",
        now: new Date().toISOString(),
      });
    default:
      throw new Error(`Unsupported action: ${action}`);
  }
};
