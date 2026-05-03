import { TodorailwayBackend } from "../../../api/todorailwayBackend";
import {
  ActionExecutionStatus,
  ActionForm,
  ActionKind,
} from "../../../bindings/contracts";

type ParamsFor<K extends ActionKind> = Omit<
  Extract<ActionForm, { type: K }>,
  "type" | "now"
>;

type ActionParamsMap = {
  [K in ActionKind]: ParamsFor<K>;
};

export type ActionRequest = {
  [K in ActionKind]: {
    kind: K;
    params: ActionParamsMap[K];
  };
}[ActionKind];

const handlers: {
  [K in ActionKind]: (
    backend: TodorailwayBackend,
    params: ActionParamsMap[K],
  ) => Promise<ActionExecutionStatus>;
} = {
  initFromNow: (backend) =>
    backend.actionFromForm({
      type: "initFromNow",
      now: new Date().toISOString(),
    }),
  start: (backend) =>
    backend.actionFromForm({ type: "start", now: new Date().toISOString() }),
  next: (backend) =>
    backend.actionFromForm({ type: "next", now: new Date().toISOString() }),
  delay: (backend, params) =>
    backend.actionFromForm({
      type: "delay",
      now: new Date().toISOString(),
      delayMinutes: params.delayMinutes,
    }),

  kill: (backend) => backend.actionFromForm({ type: "kill" }),

  terminate: (backend) =>
    backend.actionFromForm({
      type: "terminate",
      now: new Date().toISOString(),
    }),

  completeTask: (backend, params) =>
    backend.actionFromForm({
      type: "completeTask",
      taskId: params.taskId,
      now: new Date().toISOString(),
    }),

  requestReplan: (backend, params) =>
    backend.actionFromForm({
      type: "requestReplan",
      reason: params.reason,
      now: new Date().toISOString(),
    }),
  applyReplan: (backend) =>
    backend.actionFromForm({
      type: "applyReplan",
      now: new Date().toISOString(),
    }),
  declineReplan: (backend, params) =>
    backend.actionFromForm({
      type: "declineReplan",
      reason: params.reason,
      now: new Date().toISOString(),
    }),
};

export default async function handleAction<K extends ActionKind>(
  backend: TodorailwayBackend,
  action: K,
  params: ActionParamsMap[K],
) {
  return await handlers[action](backend, params);
}
