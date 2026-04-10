import { useQuery } from "@tanstack/react-query";
import { useBackend } from "../../BackendContext";

export default function useDatabaseInitStatusPolling() {
  const backend = useBackend();
  const { data } = useQuery({
    queryKey: ["DatabaseInitStatus"],
    queryFn: () => backend.getDatabaseInitStatus(),
    refetchInterval: (query) =>
      query.state.data?.status === "initializing" ||
      query.state.data == undefined
        ? 1000
        : false,
  });

  return data;
}
