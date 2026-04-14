import {
  ActionKind,
  ActionParameterCandidate,
  DispatcherInfo,
} from "../../bindings/contracts";
import { ActionRequest } from "../../logic/useOperationInfoController/module/handleAction";
import useOperationInfoController from "../../logic/useOperationInfoController/useOperationInfoController";
import AfterDepiature from "./components/AfterDepature";
import BeforeDepiature from "./components/BeforeDepature";
import Finished from "./components/Finished";
import NotInitialized from "./components/NotInitialized";

export type OpInfoAndHandler<State extends DispatcherInfo["status"]> = {
  dispInfo: DispatcherInfo & { status: State };
  availableActions: Map<ActionKind, ActionParameterCandidate>;
  runAction: (req: ActionRequest) => void;
};

export function RunDisplay() {
  const { infoFetchState, ...opInfoAndHandler } = useOperationInfoController();

  if (infoFetchState.isLoading) return <p>Loading...</p>;
  if (infoFetchState.error)
    return (
      <p style={{ color: "red" }}>Error: {infoFetchState.error.message}</p>
    );
  if (infoFetchState.isBusy) return <p>Processing...</p>;
  if (infoFetchState.pendingError)
    return (
      <p style={{ color: "red" }}>
        Pending Error: {infoFetchState.pendingError.message}
      </p>
    );
  if (!dispInfoExists(opInfoAndHandler)) return <p>No data</p>;

  return (
    <div>
      {(() => {
        if (!opInfoAndHandler.dispInfo) return;
        if (hasStatus(opInfoAndHandler, ["beforeDepature"] as const)) {
          return <BeforeDepiature {...opInfoAndHandler} />;
        }
        if (hasStatus(opInfoAndHandler, ["running", "stopping"] as const)) {
          return <AfterDepiature {...opInfoAndHandler} />;
        }
        if (hasStatus(opInfoAndHandler, ["finished"] as const)) {
          return <Finished {...opInfoAndHandler} />;
        }
        if (hasStatus(opInfoAndHandler, ["notInitialized"] as const)) {
          return <NotInitialized {...opInfoAndHandler} />;
        }
      })()}
      <p>-------------------</p>

      {opInfoAndHandler.dispInfo && (
        <pre>{JSON.stringify(opInfoAndHandler.dispInfo, null, 2)}</pre>
      )}
    </div>
  );
}

function dispInfoExists<T extends DispatcherInfo["status"]>(x: {
  dispInfo: DispatcherInfo | null;
  availableActions: Map<ActionKind, ActionParameterCandidate>;
  runAction: (req: ActionRequest) => void;
}): x is OpInfoAndHandler<T> {
  return x.dispInfo !== null;
}

// 学習メモ：
// statusedはas constでタプル型として受け取る。そうすることで、string[]のincludesではなく、リテラル型のincludesを使えるようになり、型ガードが効くようになる。
// readonlyがないと、推論の都合で、せっかくのas constのタプルであったTが(DispatherInfo["status"])[]になってしまい(array型)、型ガードがきかなくなってしまう。
// ちなみに、T[number]は、「アクセスできる index の集合（0..n）で取り出され得る 要素の型 の集合」を表しているよ
export function hasStatus<T extends readonly DispatcherInfo["status"][]>(
  x: OpInfoAndHandler<DispatcherInfo["status"]>,
  statuses: T,
): x is OpInfoAndHandler<T[number]> {
  return (statuses as readonly string[]).includes(x.dispInfo.status);
}
