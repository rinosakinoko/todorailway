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
    ioError: ApiError | null;
  };
}>;

/**
 * 
 ```
  DeepReadonly<{
  dispInfo: `useQueryにて実行されたbackend.getOperationInfo()の結果のdispatcherInfoフィールド。初回の情報取得が完了していないとき、または既存のdispatcherInfoが古くなったためキャッシュを削除しその後の情報取得完了前はnull。`
  availableActions: `利用可能なアクションのリスト。`
  runAction: `アクションを実行する関数。引数はActionRequest。アクションの実行結果は、返り値ではなく、infoFetchStateとdispInfoの変化でわかるようになっている。`
  infoFetchState: {
    isLoading: `react-queryのisPendingに相当。キャッシュされたデータがなく、クエリの実行が完了されていないときにtrueになる。`
    error: `クエリ実行時に発生したエラー;`
    isBusy: `runActionの実行中、またはI/O処理(Initializationまたはsnapshot保存)中のときにtrueになる。`
    ioError: `I/O処理の実行中または完了時に発生したエラー。`
  };
  }> 
  ```
 * 
 */
export default function useOperationInfoController(): UseOperationInfoControllerResult {
  const backend = useBackend();
  const queryClient = useQueryClient();

  // Queryでベースデータを取得する
  const opQuery = useQuery({
    queryKey: ["operationInfo"],
    queryFn: () => backend.getOperationInfo(),
  });

  // Pending state（UI向け）
  const [pendingIoJobId, setPendingIoJobId] = useState<string | null>(null);
  const [ioError, setIoError] = useState<ApiError | null>(null);

  // refs（内部用）
  // イベントリスナーやintervalのコールバックは古いstateを掴みやすいので、pendingIoJobIdの最新値を控えておき、コールバックはrefを参照するようにする。
  // しかし、あくまでも真実はstateのpendingIoJobIdである。refはあくまでも鏡。
  // 学習メモ：useRefは最レンダーしても同一オブジェクトが維持される。
  const pendingIoJobIdRef = useRef<string | null>(null);
  useEffect(() => {
    pendingIoJobIdRef.current = pendingIoJobId;
  }, [pendingIoJobId]);

  // イベントとポーリングの両方が成功しても二重適用にならないように予防。
  const appliedRef = useRef(false);

  const finishPending = useCallback(() => {
    setPendingIoJobId(null);
  }, []);

  // イベントでもポーリングでも完了通知が来たらこの関数を通ることになる。
  type ReadyOrFailed = { status: "ready" } | { status: "failed" };
  const applyCompletion = useCallback(
    (result: PendingTaskCompletionStatus & ReadyOrFailed) => {
      const current = pendingIoJobIdRef.current;
      if (!current) return;
      if (result.jobId !== current) return;
      if (appliedRef.current) return;

      appliedRef.current = true;

      if (result.status === "ready") {
        queryClient.setQueryData(["operationInfo"], result.operationInfo);
        setIoError(null);
      } else if (result.status === "failed") {
        setIoError(result.error);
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
        // アンチパターン：「到達不能」のthrowで本番を落とす（到達不能はだいたい到達する）
        if (result.status === "pending" || result.status === "notFound") {
          debugPrinter?.error("unexpected status from event", result);
          return;
        }
        return applyCompletion(result);
      });
    })();
    return () => unlisten?.();
  }, [backend, applyCompletion]);

  // polling(pneding中のみ)
  const onTimeouted = useCallback(() => {
    debugPrinter?.error(
      `ポーリングがタイム・アウトしました。(job_id = ${pendingIoJobId})`,
    );
    setIoError(apiClientError("Polling timeouted"));
    finishPending();
  }, [setIoError, finishPending]);
  const onNotFound = useCallback(() => {
    setIoError(apiClientError("Job Not Found"));
    finishPending();
  }, [setIoError, finishPending]);

  useJobCompletionPolling({
    pendingIoJobId,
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
        setIoError(null);
        return;
      }
      if (r.status === "pending") {
        appliedRef.current = false;
        setPendingIoJobId(r.jobId); // pendingIoJobIdRefの管理をするuseEffectが作動する。
      }
    },
  });

  // 学習メモ：MapをuseMemoに包むことで、参照が変化しても内容が同じなら同一のMapオブジェクトを維持できる。
  // opQuery はレンダーごとに参照が変わりやすいので、毎回Mapが作り直される可能性が高い。そのためopQueryではなくopQuery.data?.availableActionsをuseMemoの依存にする。
  const [dispInfo, availableActions] = [
    opQuery.data?.dispatcherInfo,
    useMemo(() => {
      const actions = opQuery.data?.availableActions ?? [];
      return new Map(actions.map((a) => [a.kind, a.parameterCandidate]));
    }, [opQuery.data?.availableActions]),
  ];

  const runAction = useCallback(
    (req: ActionRequest) => {
      actionMutation.mutate(req);
    },
    [actionMutation],
  );

  return {
    dispInfo: dispInfo ?? null,
    availableActions,
    runAction,
    infoFetchState: {
      isLoading: opQuery.isPending,
      error: opQuery.error ?? null,
      isBusy: actionMutation.isPending || !!pendingIoJobId,
      ioError,
    },
  };
}

/*
# 学習メモ：useMemo,useCallbackの使いどころと注意点

## useMemo利点と使いどころ
- パフォーマンスの最適化: 計算コストの高い処理や、頻繁に再生成される関数をメモ化することで、不要な再計算や再生成を避けることができる。ただし、軽い計算ならメモ可自体のコストのほうが大きくなる。
- 参照が安定する(重要): Reactは基本的に「参照が違う＝別物」として扱う。そのため、毎回new Mapや {}を作成すると、中身尾が同じでも別物になり、子がサイレンダーしてしまう。依存配列の値が変わらない限り、同一の参照を維持する(=毎回 new Map()しない)useMemoやuseCallbackは、子の不必要な再レンダリングを防ぐのに役立つ。

## useCallback利点と使いどころ
- 関数の参照を安定させる: useCallbackは関数をメモ化するため、依存配列の値が変わらない限り、同一の関数参照を維持する。これにより、子コンポーネントに関数をpropsで渡す際に、子の不必要な再レンダリングを防ぐことができる。
- イベントハンドラや外部へのコールバック関数: イベントリスナーや外部APIへのコールバック関数など、頻繁に生成される関数をメモ化することで、パフォーマンスの最適化やバグの防止につながる。 特に、useEffectの依存配列に関数を入れる場合は、useCallbackでメモ化しないと無限ループになることがある(再レンダーされるごとに別物として関数が生成されると、useEffectが常時再実行されてしまうため)。

## useMemoとuseCallbackの違い
- useMemoは値をメモ化するのに対し、useCallbackは関数をメモ化する。useCallback(fn, deps)はuseMemo(() => fn, deps)のシンタックスシュガー。根本的な考え方は同じ。関数もオブジェクトと同じで、参照が変わると別物になるため、useCallbackでメモ化することで、関数の参照を安定させることができる。

## useMemo,useCallback使わなくていい場面

- 子に渡してない、useEffectにも入れてない “ローカル変数/関数”
- 軽いコンポーネントで、再レンダーしても問題ない

## useMemo,useCallback積極的に使うべき基準

1. 参照の安定が挙動に影響するなら使う
  - 依存配列、購読解除、refetchInterval、イベントリスナーなど。
  - これは最適化というよりもバグ防止。
2. 重いなら計測してから使う
  - 体感でカクつく等の場合、ReactDevtoolsProfilerで明らかに重いとわかってから使う。


## 注意点

1. 依存配列ミスで古い値を掴む(最悪)
  - 依存がずれると、更新されない・古い値で計算してしまうなどのバグになる。
  - 依存する値が本当に正しいかどうか常に意識すること。
2. メモ化しても子が再レンダーすることは普通にある
  - useMemoは「この値を再利用する」だけで、再レンダーを止めることはない。
  - 再レンダー抑止は、React.memo(child)側とのセットが必要。
3. メモ化は状態管理の代用品ではない
  - useMemoやuseCallbackはあくまでも「参照の安定」を提供するものであって、状態管理もどきをやり始めると死ぬ。
  - 状態管理にはuseStateやuseRefを使うべき。
4. 早すぎる最適化は設計を腐らせる
  - メモ化だらけのコードは可読性が低い。そして依存配列だらけで変更に弱い。
  - まずはわかりやすく書いて問題が出た場所にだけ入れること。


## まとめ
- Effect/購読/イベント絡み → useCallback は積極的に使う（バグ防止）
- Map/配列/オブジェクトをpropsで渡す → useMemo を検討（参照安定）
- なんとなく全部 → やめる（依存ミスが増える）
- カクつき → まずProfilerで犯人を見つける
*/
