import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useBackend } from "../../api/BackendContext";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  ActionKind,
  ActionParameterCandidate,
  ApiError,
  DispatcherInfo,
  PendingTaskCompletionStatus,
} from "../../bindings/contracts";
import { UnlistenFn } from "../../api/todorailwayBackend";
import handleAction, { ActionRequest } from "./module/handleAction";
import apiClientError from "../../utils/apiClientError";
import { debugPrinter } from "../../devtools/debugPrinter";
import useJobCompletionPolling from "./module/useOperationInfoPolling";
import { DeepReadonly } from "../../utils/customUtilityTypes";

export type UseOperationInfoControllerResult = DeepReadonly<{
  dispInfo: DispatcherInfo | null;
  availableActions: Map<ActionKind, ActionParameterCandidate>;
  runAction: (req: ActionRequest) => void;

  infoFetchState: {
    isLoading: boolean;
    error: Error | null;
    isBusy: boolean;
    pendingJobId: string | null;
    pendingError: ApiError | null;
  };
}>;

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

  // polling(pneding中のみ)
  const onTimeouted = useCallback(() => {
    debugPrinter?.error(
      `ポーリングがタイム・アウトしました。(job_id = ${pendingJobId})`,
    );
    setPendingError(apiClientError("Polling timeouted"));
    finishPending();
  }, [setPendingError, finishPending]);
  const onNotFound = useCallback(() => {
    setPendingError(apiClientError("Job Not Found"));
    finishPending();
  }, [setPendingError, finishPending]);

  useJobCompletionPolling({
    pendingJobId,
    onJobCompleted: applyCompletion,
    onTimeouted,
    onNotFound,
  });

  // Mutation

  const actionMutation = useMutation({
    mutationFn: ({ kind, params }: ActionRequest) =>
      handleAction(backend, kind, params),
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

  const [dispInfo, availableActions] = [
    opQuery.data?.dispatcherInfo,
    useMemo(
      () =>
        new Map(
          opQuery.data?.availableActions.map((a) => [
            a.kind,
            a.parameterCandidate,
          ]),
        ),
      [opQuery],
    ),
  ];

  return {
    dispInfo: dispInfo ?? null,
    availableActions,
    runAction: (req: ActionRequest) => actionMutation.mutate(req),

    infoFetchState: {
      isLoading: opQuery.isPending,
      error: opQuery.error ?? null,
      isBusy: actionMutation.isPending || !!pendingJobId,
      pendingError,
      pendingJobId,
    },
  };
}
