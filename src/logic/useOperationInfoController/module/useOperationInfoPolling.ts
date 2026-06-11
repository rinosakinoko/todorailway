import { useEffect, useMemo, useRef } from "react";
import { useQuery } from "@tanstack/react-query";
import { useBackend } from "../../../api/BackendContext";
import { ApiError, OperationInfo } from "../../../bindings/contracts";

type Ready = { status: "ready"; jobId: string; operationInfo: OperationInfo };
type Failed = { status: "failed"; jobId: string; error: ApiError };
type Completed = Ready | Failed;

type Props = {
  pendingIoJobId: string | null;
  onJobCompleted: (result: Completed) => void;
  onTimeouted: () => void;
  onNotFound: () => void;
};

const TIMEOUT_MS = 10_000;
const INTERVAL_MS = 1000;
const NOT_FOUND_LIMIT = 3;

export default function useJobCompletionPolling({
  pendingIoJobId,
  onJobCompleted,
  onTimeouted,
  onNotFound,
}: Props) {
  const backend = useBackend();

  const startedAtRef = useRef<number>(0);
  const notFoundCountRef = useRef<number>(0);

  // jobが変わったらカウンタ類をリセット
  useEffect(() => {
    startedAtRef.current = Date.now();
    notFoundCountRef.current = 0;
  }, [pendingIoJobId]);

  const q = useQuery({
    queryKey: ["checkJobCompletion", pendingIoJobId],
    enabled: !!pendingIoJobId,
    queryFn: () => backend.checkJobCompletion(pendingIoJobId!), // enabledでnullは来ない想定
    refetchInterval: (query) => {
      if (!pendingIoJobId) return false;

      const elapsed = Date.now() - startedAtRef.current;
      if (elapsed >= TIMEOUT_MS) return false;

      const s = query.state.data?.status;
      // notFoundの停止判定は「現時点のカウント」で行う（増やすのはuseEffect側）
      const shouldContinue =
        s == null ||
        s === "pending" ||
        (s === "notFound" && notFoundCountRef.current < NOT_FOUND_LIMIT);

      return shouldContinue ? INTERVAL_MS : false;
    },
  });

  // notFound を“データの変化”に応じて数える（副作用はここ）
  useEffect(() => {
    if (!pendingIoJobId) return;
    if (q.data?.status === "notFound") notFoundCountRef.current += 1;
  }, [pendingIoJobId, q.data?.status]);

  // 結果に応じてコールバック（副作用はここ）
  useEffect(() => {
    if (!pendingIoJobId) return;

    const elapsed = Date.now() - startedAtRef.current;

    // タイムアウト
    if (elapsed >= TIMEOUT_MS) {
      // まだ完了してないならtimeout扱い
      if (
        !q.data ||
        q.data.status === "pending" ||
        q.data.status === "notFound"
      ) {
        onTimeouted();
      }
      return;
    }

    // notFound 規定回数超え
    if (
      q.data?.status === "notFound" &&
      notFoundCountRef.current >= NOT_FOUND_LIMIT
    ) {
      onNotFound();
      return;
    }

    // 完了
    if (q.data?.status === "ready" || q.data?.status === "failed") {
      onJobCompleted(q.data);
      return;
    }
  }, [pendingIoJobId, q.data, onJobCompleted, onTimeouted, onNotFound]);

  // 使うなら loading 状態も返す
  return useMemo(
    () => ({
      data: q.data,
      isLoading: q.isPending,
    }),
    [q.data, q.isPending],
  );
}
