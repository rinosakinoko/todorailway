import { TodorailwayHandler } from "../../api/todorailwayBackend";
import { ActionKind } from "../../bindings/contracts";

export const handleAction = async (action: ActionKind) => {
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
