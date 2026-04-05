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
  operationInfo: OperationInfo | undefined;
  isLoading: boolean;
  error: Error | null;
  runAction: (kind: ActionKind) => void;
  isBusy: boolean;
  pendingJobId: string | null;
  pendingError: ApiError | null;
};

export default function useOperationInfoController(): UseOperationInfoControllerResult {
  /*
     フック内部に閉じ込める：

listen 登録
ポーリング開始/停止
pendingJobIdRef、二重適用ガード
applyCompletion（出口を統一） 

!実装のポイント
真実は pendingJobId だけ（refは同期用の読み取り鏡）
完了の出口は1つ（emit/polling/timeout/notFound すべてここを通す）
ポーリングは必ず cleanup
二重適用は boolean で十分（jobIdを保存する必要すらない場合が多い）
queryClient.setQueryData(["operationInfo"], ...) はフックの内部に閉じる
     */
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
  const pendingJobIdRef = useRef<string | null>(null);
  useEffect(() => {
    pendingJobIdRef.current = pendingJobId;
  }, [pendingJobId]);

  // イベントとポーリングの両方が成功しても二重適用にならないように予防。
  const appliedRef = useRef(false);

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
    const timer = setInterval(async () => {
      loops++;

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

      debugPrinter?.log("ポーリングに成功しました");
      applyCompletion(res);
      clearInterval(timer);

      if (loops >= 50) {
        clearInterval(timer);
        debugPrinter?.error("ポーリングがタイムアウトしました。");
        setPendingError(apiClientError("Polling timeouted"));
        finishPending();
      }
    }, 200);

    return () => clearInterval(timer);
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
        setPendingJobId(r.jobId);
      }
    },
  });

  return {
    operationInfo: opQuery.data,
    isLoading: opQuery.isPending,
    error: opQuery.error ?? null,

    runAction: (kind: ActionKind) => actionMutation.mutate(kind),
    isBusy: actionMutation.isPending || !!pendingJobId,

    pendingJobId,
    pendingError,
  };
}
