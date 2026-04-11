import { useQuery } from "@tanstack/react-query";
import { useBackend } from "../../BackendContext";
import { useRef } from "react";
import { ApiError, OperationInfo } from "../../../bindings/contracts";
import { debugPrinter } from "../../../devtools/debugPrinter";

type jobCompletedHandler = (
  result:
    | ({
        status: "ready";
        jobId: string;
        operationInfo: OperationInfo;
      } & {
        status: "ready";
      })
    | ({
        status: "failed";
        jobId: string;
        error: ApiError;
      } & {
        status: "failed";
      }),
) => void;

type timeoutHandler = () => void;
type jobNotFoundHandler = () => void;

const TIMEOUT_MS = 10_000;

export default function useJobCompletionPolling(
  pendingJobId: string | null,
  onJobCompleted: jobCompletedHandler,
  onTimeouted: timeoutHandler,
  onNotFound: jobNotFoundHandler,
) {
  const backend = useBackend();
  const startedAtRef = useRef<number>(Date.now());
  const notFoundCountRef = useRef<number>(0);

  const q = useQuery({
    queryKey: ["checkJobCompletion"],
    queryFn: () => {
      if (!!pendingJobId) return backend.checkJobCompletion(pendingJobId);
    },
    enabled: !!pendingJobId,
    refetchInterval: (query) => {
      const elapsed = Date.now() - startedAtRef.current;
      if (elapsed >= TIMEOUT_MS) return false;

      const s = query.state.data?.status;
      if (s === "notFound") notFoundCountRef.current += 1;
      const shouldRefetch =
        s === "pending" || s == undefined || notFoundCountRef.current < 3;
      return shouldRefetch ? 1000 : false;
    },
  });

  const elapsed = Date.now() - startedAtRef.current;
  const timeOut = elapsed >= TIMEOUT_MS;

  if (timeOut && (!q.data || q.data.status === "pending")) {
    onTimeouted();
    return;
  } else if (!q.data || q.data.status === "pending") {
    // q.data.statusが"pending"またはundefinedになるのは、timeoutしたときのみ。timeoutしていないならば再度リクエストが送られるためここまで"pendingまたはundefinedが来ることはない。また、timeoutしているのなら、上記のifに引っかかるはず。
    debugPrinter?.error(`到達不可能なエラー ${q.data}`);
  } else if (q.data?.status === "notFound") {
    onNotFound();
  } else {
    onJobCompleted(q.data);
  }
}
