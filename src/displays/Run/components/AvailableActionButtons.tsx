import { ActionCommandSpec, ActionKind } from "../../../bindings/contracts";

export default function AvailableActionButtons({
  actionHandler,
  availableActions,
  isBusy,
}: {
  actionHandler: (kind: ActionKind) => void;
  availableActions: ActionCommandSpec[] | undefined;
  isBusy: boolean;
}) {
  if (!availableActions) return;
  return (
    <>
      {availableActions.map((spec) => (
        <button
          key={spec.kind}
          onClick={() => actionHandler(spec.kind)}
          disabled={isBusy} // アクション実行中や、完了待ちのジョブがあるときは、他のアクションを受け付けないようにする
        >
          {spec.kind}
        </button>
      ))}
    </>
  );
}
