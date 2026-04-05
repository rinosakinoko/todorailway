import { TodorailwayBackend } from "../../../api/todorailwayBackend";
import { ActionForm, ActionKind } from "../../../bindings/contracts";
import { useBackend } from "../../BackendContext";

export const handleAction = async (
  backend: TodorailwayBackend,
  action: ActionKind,
) => {
  const actionFromForm = (f: ActionForm) => backend.actionFromForm(f);
  switch (action) {
    case "initFromNow":
      return await actionFromForm({
        type: "initFromNow",
        now: new Date().toISOString(),
      });

    case "kill":
      return await actionFromForm({ type: "kill" });
    case "start":
      return await actionFromForm({
        type: "start",
        now: new Date().toISOString(),
      });

    case "next":
      return await actionFromForm({
        type: "next",
        now: new Date().toISOString(),
      });

    case "end":
      return await actionFromForm({
        type: "end",
        now: new Date().toISOString(),
      });
    case "completeTask":
      return await actionFromForm({
        type: "completeTask",
        taskId: "example_task_id",
        now: new Date().toISOString(),
      });
    case "requestReplan":
      return await actionFromForm({
        type: "requestReplan",
        reason: "ユーザーのリクエスト",
        now: new Date().toISOString(),
      });

    case "applyReplan":
      return await actionFromForm({
        type: "applyReplan",
        now: new Date().toISOString(),
      });

    case "declineReplan":
      return await actionFromForm({
        type: "declineReplan",
        reason: "ユーザーのリクエストを拒否",
        now: new Date().toISOString(),
      });
    default:
      throw new Error(`Unsupported action: ${action}`);
  }
};
