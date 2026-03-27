import { useQuery } from "@tanstack/react-query";
import { TodorailwayHandler, UnlistenFn } from "../../api/todorailwayBackend";
import { ApiError } from "../../bindings/contracts";
import { handleAction } from "./logic/handleAction";
import { useEffect, useRef, useState } from "react";
import { debugPrinter } from "../../devtools/debugPrinter";

import { applyCompletion } from "./logic/applyCompletion";
import AvailableActionButtons from "./components/AvailableActionButtons";

const fetchOperationInfo = async () => {
  return await TodorailwayHandler.getInstance().backend.getOperationInfo();
};

export function RunDisplay() {
  const { isPending, isError, data, error } = useQuery({
    queryKey: ["operationInfo"],
    queryFn: fetchOperationInfo,
  });

  const [pendingJobId, setPendingJobId] = useState<string | null>(null);
  const [pendingError, setPendingError] = useState<ApiError | null>(null);

  // 適用済みJobのIdを保持。= 二重適用防止
  const appliedJobIdRef = useRef<string | null>(null);
  const pendingJobIdRef = useRef<string | null>(null);

  // ポーリングをぶん回すやつ
  useEffect(() => {
    pendingJobIdRef.current = pendingJobId;
    if (!pendingJobId) return;

    // ポーリング用
    let timerLoops = 0;
    let notFoundCount = 0;
    let timer = setInterval(async () => {
      timerLoops++;
      try {
        const result =
          await TodorailwayHandler.getInstance().backend.checkJobCompletion(
            pendingJobId,
          );

        if (result.status === "pending") return;
        if (result.status === "notFound") {
          notFoundCount++;
          if (notFoundCount <= 5) return; // 最初の5回は、準備が整っていない可能性を考慮して猶予。
          setPendingError({ message: "Job not found", details: null } as any);
          setPendingJobId(null);

          clearInterval(timer);
          return;
        }
        applyCompletion(
          result,
          { setPendingJobId, setPendingError },
          { pendingJobIdRef, appliedJobIdRef },
        );
        clearInterval(timer);

        debugPrinter?.log("polling result", result);
      } catch (e) {
        debugPrinter?.error("Error checking job completion:", e);
        clearInterval(timer);
      } finally {
        if (timerLoops >= 120) {
          clearInterval(timer);
          setPendingError({
            message: "Polling timeouted",
            details: null,
          } as any);
          setPendingJobId(null);
        }
      }
    }, 200);

    return () => clearInterval(timer);
  }, [pendingJobId]);

  // listenerをセットするやつ
  useEffect(() => {
    let unlisten: UnlistenFn | null = null;

    // 学習メモ：useEffect内では、async関数を直接渡せないので、IIFEで囲む。
    // useEffect(async () => { ... }) とすると、返り値が Promise になって cleanup関数を返せなくなるので避ける、というのが定石
    (async () => {
      unlisten =
        await TodorailwayHandler.getInstance().backend.listenPendingTaskCompleted(
          (result) => {
            applyCompletion(
              result,
              { setPendingJobId, setPendingError },
              { pendingJobIdRef, appliedJobIdRef },
            );
          },
        );
    })();

    return () => {
      unlisten?.();
    };
  }, []);
  // 学習メモ：useEffectが関数を返すようにすると、コンポーネントの破棄時やdeps変化に伴うeffect再実行直前に実行される。今まで使用していたリソースを解放することに使ったりする。俗にクリーンアップ関数と呼ばれている。
  // クリーンアップ関数。コンポーネントがアンマウントされたりしたときに、イベントリスナーを解除するために使う。

  // 学習メモ：useEffectのdepsを[]にすると、コンポーネントがマウントされた初回のみ二実行される。再描画時は実行されない。
  // 一般にuseEffectの内部で使用している変数や関数などは、depsに入れておくと安心。万が一変化したときにも最新状態を追いかけることができるからね。

  return (
    <div>
      <h1>Run Display</h1>
      {isPending && <p>Loading...</p>}
      {isError && <p>Error: {error.message}</p>}
      {data && (
        <AvailableActionButtons
          handlers={{ handleAction, setPendingJobId, setPendingError }}
          availableActions={data.availableActions}
          pendingJobExists={!!pendingJobId}
        />
      )}

      {pendingJobId && <p>Processing... job_id={pendingJobId}</p>}
      {pendingError && (
        <p style={{ color: "red" }}>Failed: {pendingError.message}</p>
      )}

      {data && <pre>{JSON.stringify(data, null, 2)}</pre>}
    </div>
  );
}
