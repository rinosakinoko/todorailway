import {
  useMutation,
  UseMutationResult,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";
import { TodorailwayHandler, UnlistenFn } from "../api/todorailwayBackend";
import {
  ActionCommandSpec,
  ActionExecutionStatus,
  ActionKind,
  ApiError,
  PendingTaskCompletionStatus,
} from "../bindings/contracts";
import { handleAction } from "./RunDisplayParts/handleAction";
import { useEffect, useRef, useState } from "react";
import { debugPrinter } from "../devtools/debugPrinter";

const fetchOperationInfo = async () => {
  return await TodorailwayHandler.getInstance().backend.getOperationInfo();
};

const availableActionsToButtons = (
  actionMutation: UseMutationResult<
    ActionExecutionStatus,
    Error,
    ActionKind,
    unknown
  >,
  availableActions: ActionCommandSpec[],
  pendingJobExists: boolean,
) => {
  return availableActions.map((spec) => (
    <button
      key={spec.kind}
      onClick={() => actionMutation.mutate(spec.kind)}
      disabled={actionMutation.isPending || pendingJobExists} // アクション実行中や、完了待ちのジョブがあるときは、他のアクションを受け付けないようにする
    >
      {spec.kind}
    </button>
  ));
};

export function RunDisplay() {
  // 学習メモ：Appで作ったqueryClientをここで使う。
  const queryClient = useQueryClient();

  const { isPending, isError, data, error } = useQuery({
    queryKey: ["operationInfo"],
    queryFn: fetchOperationInfo,
  });

  const [pendingJobId, setPendingJobId] = useState<string | null>(null);
  const [pendingError, setPendingError] = useState<ApiError | null>(null);

  const appliedJobIdRef = useRef<string | null>(null);

  const applyCompletion = (result: PendingTaskCompletionStatus) => {
    const pendingJobId = pendingJobIdRef.current;
    // 完了待ちJobがないなら無視。
    if (!pendingJobId) {
      debugPrinter?.log("実行待ちねぇじゃん");
      return;
    }
    // 返ってきたidが完了待ちしているもののidでなければ無視。
    if (result.jobId !== pendingJobId) {
      debugPrinter?.warn(
        `Unknown Id. Expected "${pendingJobId}", but recieved "${result.jobId}"`,
      );
      return;
    }
    // 二重適用防止(イベント＋ポーリングが同時に当たるケース)
    if (appliedJobIdRef.current === pendingJobId) {
      debugPrinter?.log("二重適用検知");
      return;
    }
    appliedJobIdRef.current = pendingJobId;

    if (result.status === "ready") {
      queryClient.setQueryData(["operationInfo"], result.operationInfo);
      setPendingError(null);
      debugPrinter?.log("polled data applied!");
    } else if (result.status === "failed") {
      setPendingError(result.error);
    }
    setPendingJobId(null);
    pendingJobIdRef.current = null;
  };

  const pendingJobIdRef = useRef<string | null>(null);
  useEffect(() => {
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
          pendingJobIdRef.current = null;
          clearInterval(timer);
          return;
        }
        applyCompletion(result);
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
          pendingJobIdRef.current = null;
        }
      }
    }, 200);
  }, [pendingJobId]);

  useEffect(() => {
    let unlisten: UnlistenFn | null = null;

    // 学習メモ：useEffect内では、async関数を直接渡せないので、IIFEで囲む。
    // useEffect(async () => { ... }) とすると、返り値が Promise になって cleanup関数を返せなくなるので避ける、というのが定石
    (async () => {
      unlisten =
        await TodorailwayHandler.getInstance().backend.listenPendingTaskCompleted(
          (result) => {
            applyCompletion(result);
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

  const actionMutation = useMutation({
    mutationFn: handleAction,
    onSuccess: (actionExecutionStatus) => {
      debugPrinter?.log("mutation result", actionExecutionStatus);
      // 即時対応できるもの
      if (actionExecutionStatus.status === "ready") {
        queryClient.setQueryData(
          ["operationInfo"],
          actionExecutionStatus.operationInfo,
        );
        setPendingError(null);
        return;
      }

      // 遅延反映のもの(主にI/Oが関わるもの)
      // PendingJobIdをセットすることで、上記useEffectが発動するようにしている
      if (actionExecutionStatus.status === "pending") {
        setPendingJobId(actionExecutionStatus.jobId);
        pendingJobIdRef.current = actionExecutionStatus.jobId;
        setPendingError(null);
        return;
      }
    },
  });

  return (
    <div>
      <h1>Run Display</h1>
      {isPending && <p>Loading...</p>}
      {isError && <p>Error: {error.message}</p>}
      {data &&
        availableActionsToButtons(
          actionMutation,
          data.availableActions,
          !!pendingJobId,
        )}

      {pendingJobId && <p>Processing... job_id={pendingJobId}</p>}
      {pendingError && (
        <p style={{ color: "red" }}>Failed: {pendingError.message}</p>
      )}

      {data && <pre>{JSON.stringify(data, null, 2)}</pre>}
    </div>
  );
}
