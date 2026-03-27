import { RefObject, SetStateAction } from "react";
import {
  ApiError,
  PendingTaskCompletionStatus,
} from "../../../bindings/contracts";
import { debugPrinter } from "../../../devtools/debugPrinter";
import { useQueryClient } from "@tanstack/react-query";

export const applyCompletion = (
  result: PendingTaskCompletionStatus,
  handlers: {
    setPendingError: (value: SetStateAction<ApiError | null>) => void;
    setPendingJobId: (value: SetStateAction<string | null>) => void;
  },
  refs: {
    pendingJobIdRef: RefObject<string | null>;
    appliedJobIdRef: RefObject<string | null>;
  },
) => {
  const { setPendingError, setPendingJobId } = handlers;
  const { pendingJobIdRef, appliedJobIdRef } = refs;
  const queryClient = useQueryClient(); // 学習メモ：Appで作ったqueryClientをここで使う。
  const pendingJobId = pendingJobIdRef.current;
  // 完了待ちJobがないなら無視。
  if (!pendingJobId) {
    debugPrinter?.log("実行待ちJob未登録...");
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
};
