import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useBackend } from "../BackendContext";
import { useCallback, useEffect, useRef, useState } from "react";
import {
  ActionKind,
  ApiError,
  OperationInfo,
  PendingTaskCompletionStatus,
} from "../../bindings/contracts";
import { UnlistenFn } from "../../api/todorailwayBackend";
import { handleAction } from "./module/handleAction";
import apiClientError from "../../utils/apiClientError";
import { debugPrinter } from "../../devtools/debugPrinter";

export type UseOperationInfoControllerResult = {
  operationInfo: OperationInfo | null;
  isLoading: boolean;
  error: Error | null;
  runAction: (kind: ActionKind) => void;
  isBusy: boolean;
  pendingJobId: string | null;
  pendingError: ApiError | null;
};

export default function useOperationInfoController(): UseOperationInfoControllerResult {
  const backend = useBackend();
  const queryClient = useQueryClient();

  // Queryでベースデータを取得する
  const opQuery = useQuery({
    queryKey: ["operationInfo"],
    queryFn: () => backend.getOperationInfo(),
  });

  // Pending state（UI向け）
  const [pendingJobId, setPendingJobId] = useState<string | null>(null);
  const [pendingError, setPendingError] = useState<ApiError | null>(null);

  // refs（内部用）
  // イベントリスナーやintervalのコールバックは古いstateを掴みやすいので、pendingJobIdの最新値を控えておき、コールバックはrefを参照するようにする。
  // しかし、あくまでも真実はstateのpendingJobIdである。refはあくまでも鏡。
  // 学習メモ：useRefは最レンダーしても同一オブジェクトが維持される。
  const pendingJobIdRef = useRef<string | null>(null);
  useEffect(() => {
    pendingJobIdRef.current = pendingJobId;
  }, [pendingJobId]);

  // イベントとポーリングの両方が成功しても二重適用にならないように予防。
  const appliedRef = useRef(false);

  // 学習メモ： `useCallback()`のつかいどころ
  // アロー関数を変数に代入するタイプの関数は最レンダーされるたびに別物として生成される。
  // そのため、useEffectなどの依存に関数が入ると無限ループになるなど地獄が起こりやすい。
  // その解決策としてuseCallbackを使うことで、依存配列が変わらない限り関数の参照が同一になるのだ。
  // 下記のいずれかに該当するときに使おう
  // 1. その関数を useEffect / useMemo の依存配列に入れる
  // 2. その関数を React.memo された子にpropsで渡す
  // 3. その関数を「購読」「登録」「イベントハンドラ」として外部に渡す（listen/addEventListener等）
  const finishPending = useCallback(() => {
    setPendingJobId(null);
  }, []);

  // イベントでもポーリングでも完了通知が来たらこの関数を通ることになる。
  type ReadyOrFailed = { status: "ready" } | { status: "failed" };
  const applyCompletion = useCallback(
    (result: PendingTaskCompletionStatus & ReadyOrFailed) => {
      const current = pendingJobIdRef.current;
      if (!current) return;
      if (result.jobId !== current) return;
      if (appliedRef.current) return;

      appliedRef.current = true;

      if (result.status === "ready") {
        queryClient.setQueryData(["operationInfo"], result.operationInfo);
        setPendingError(null);
      } else if (result.status === "failed") {
        setPendingError(result.error);
      }
      finishPending();
    },
    [finishPending, queryClient],
  );

  // Listen（常時）
  useEffect(() => {
    let unlisten: UnlistenFn | null = null;
    (async () => {
      unlisten = await backend.listenPendingTaskCompleted((result) => {
        if (result.status === "pending" || result.status === "notFound")
          throw new Error(
            "到達不能なエラー:pending,notfoundがemitされました。",
          );
        return applyCompletion(result);
      });
    })();
    return () => unlisten?.();
  }, [backend, applyCompletion]);

  // Polling（pending中のみ）
  useEffect(() => {
    if (!pendingJobId) return;

    appliedRef.current = false;

    setPendingError(null);

    let notFound = 0;
    let loops = 0;
    const maxLoop = 50;
    debugPrinter?.log(`ポーリングを開始しました。(job_id = ${pendingJobId})`);

    const timer = setInterval(async () => {
      loops++;
      debugPrinter?.log(`ポーリング ${loops}/${maxLoop}回目`);
      if (loops >= maxLoop) {
        debugPrinter?.error(
          `ポーリングがタイム・アウトしました。(job_id = ${pendingJobId})`,
        );
        setPendingError(apiClientError("Polling timeouted"));
        finishPending();
        clearInterval(timer);
      }

      const res = await backend.checkJobCompletion(pendingJobId);

      if (res.status === "pending") return;
      if (res.status === "notFound") {
        notFound++;
        if (notFound <= 3) return;
        setPendingError(apiClientError("Job Not Found"));
        finishPending();
        clearInterval(timer);
        return;
      }

      debugPrinter?.log(
        `ポーリングに成功しました。(ポーリング ${loops}/${maxLoop}回目)`,
      );

      applyCompletion(res);
      clearInterval(timer);
    }, 200);

    return () => {
      clearInterval(timer);
      debugPrinter?.log(`ポーリングを終了しました。(job_id = ${pendingJobId})`);
    };
  }, [backend, pendingJobId, applyCompletion, finishPending]);

  // Mutation
  const actionMutation = useMutation({
    mutationFn: (kind: ActionKind) => handleAction(backend, kind),
    onSuccess: (r) => {
      if (r.status === "ready") {
        queryClient.setQueryData(["operationInfo"], r.operationInfo);
        setPendingError(null);
        return;
      }
      if (r.status === "pending") {
        appliedRef.current = false;
        setPendingJobId(r.jobId); // pendingJobIdRefの管理をするuseEffectが作動する。
      }
    },
  });

  return {
    operationInfo: opQuery.data ?? null,
    isLoading: opQuery.isPending,
    error: opQuery.error ?? null,

    runAction: (kind: ActionKind) => actionMutation.mutate(kind),
    isBusy: actionMutation.isPending || !!pendingJobId,

    pendingJobId,
    pendingError,
  };
}
