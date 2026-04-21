import { useQuery } from "@tanstack/react-query";
import { useBackend } from "../../../api/BackendContext";
import { useRef } from "react";
import { DatabaseInitStatus } from "../../../bindings/contracts";
import apiClientError from "../../../utils/apiClientError";

const TIMEOUT_MS = 10_000;

export default function useDatabaseInitStatusPolling() {
  const backend = useBackend();
  const startedAtRef = useRef<number>(Date.now());

  const q = useQuery({
    queryKey: ["DatabaseInitStatus"],
    queryFn: () => backend.getDatabaseInitStatus(),
    refetchInterval: (query) => {
      const elapsed = Date.now() - startedAtRef.current;
      if (elapsed >= TIMEOUT_MS) return false;

      const s = query.state.data?.status;
      return s === "initializing" || s == undefined ? 1000 : false;
    },
  });

  const elapsed = Date.now() - startedAtRef.current;
  const timeOut = elapsed >= TIMEOUT_MS;

  const data: DatabaseInitStatus | undefined =
    timeOut && (!q.data || q.data.status === "initializing")
      ? {
          status: "failed",
          error: apiClientError(
            "データベースの初期化処理待ちがタイム・アウトしました。アプリを再起動してください。",
          ),
        }
      : q.data;
  return { data, isLoading: q.isLoading };
}
