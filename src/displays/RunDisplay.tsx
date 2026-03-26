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
} from "../bindings/contracts";
import { handleAction } from "./RunDisplayParts/handleAction";
import { useEffect, useRef, useState } from "react";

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

  const pendingJobIdRef = useRef<string | null>(null);
  useEffect(() => {
    pendingJobIdRef.current = pendingJobId;

    if (!pendingJobId) return;

    // ポーリング用
    let timerLoop = 0;
    let timerId = setInterval(async () => {
      timerLoop++;
      try {
        const result =
          await TodorailwayHandler.getInstance().backend.checkJobCompletion(
            pendingJobId,
          );
        console.log("polling result", result);
      } catch (e) {
        console.error("Error checking job completion:", e);
      } finally {
        if (timerId && timerLoop >= 120) {
          clearInterval(timerId);
        }
      }
    }, 50);
  }, [pendingJobId]);

  useEffect(() => {
    let unlisten: UnlistenFn | null = null;

    // 学習メモ：useEffect内では、async関数を直接渡せないので、IIFEで囲む。
    // useEffect(async () => { ... }) とすると、返り値が Promise になって cleanup関数を返せなくなるので避ける、というのが定石
    (async () => {
      unlisten =
        await TodorailwayHandler.getInstance().backend.listenPendingTaskCompleted(
          (result) => {
            const currentJobId = pendingJobIdRef.current;
            console.log("current pending", currentJobId);

            if (!pendingJobId) return; //pendingじゃないなら無視
            if (result.jobId !== currentJobId) return; // 安全対策

            if (result.status === "ready") {
              queryClient.setQueryData(["operationInfo"], result.operationInfo);
              setPendingJobId(null);
              setPendingError(null);
              return;
            } else if (result.status === "failed") {
              setPendingJobId(null);
              setPendingError(result.error);
              return;
            }
          },
        );
    })();

    return () => {
      unlisten?.();
    };
  }, [queryClient]);
  // 学習メモ：useEffectが関数を返すようにすると、コンポーネントの破棄時やdeps変化に伴うeffect再実行直前に実行される。今まで使用していたリソースを解放することに使ったりする。俗にクリーンアップ関数と呼ばれている。
  // クリーンアップ関数。コンポーネントがアンマウントされたり、pendingJobIdが変わったりしたときに、イベントリスナーを解除するために使う。

  // 学習メモ：useEffectのdepsにqueryClientを入れているのは、lint/規約的に「参照してるものは入れよう」という事になってるから。実際にはAppで作ったqueryClientは変わらないはずだけど、React Queryのドキュメントでは、queryClientを使うときはdepsに入れることが推奨されている。
  // 一般にuseEffectの内部で使用している変数や関数などは、depsに入れておくと安心。万が一変化したときにも最新状態を追いかけることができるからね。

  const actionMutation = useMutation({
    mutationFn: handleAction,
    onSuccess: (actionExecutionStatus) => {
      console.log("mutation result", actionExecutionStatus);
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
