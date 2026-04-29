import useDatabaseInitStatusPolling from "./module/usePolling";
import { DatabaseInitStatus } from "../../bindings/contracts";
import { DeepReadonly } from "../../utils/customUtilityTypes";
export default function useDatabaseInitInfo(): DeepReadonly<{
  initInfo: DatabaseInitStatus;
  isReady: boolean;
  isFailed: boolean;
  isLoading: boolean;
  errorMessage: string | null;
}> {
  const { data, isLoading } = useDatabaseInitStatusPolling();

  const errorMessage =
    data?.status === "failed"
      ? `${data.error.message}: ${data.error.details}`
      : null;
  return {
    initInfo: data ?? { status: "initializing" },
    isReady: data?.status === "ready",
    isFailed: data?.status === "failed",
    errorMessage,
    isLoading,
  };
}
