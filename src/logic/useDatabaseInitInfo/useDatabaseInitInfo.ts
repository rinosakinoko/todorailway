import { UnlistenFn } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { useBackend } from "../BackendContext";
import { debugPrinter } from "../../devtools/debugPrinter";
import useDatabaseInitStatusPolling from "./module/usePolling";

export default function useDatabaseInitInfo(): [boolean, string | null] {
  const [dbReady, setDbReady] = useState(false);
  const [dbError, setDbError] = useState<string | null>(null);
  const backend = useBackend();
  const dbInitStatus = useDatabaseInitStatusPolling();

  useEffect(() => {
    if (!dbInitStatus) return;
    debugPrinter?.log("database initialization status catched!");
    if (dbInitStatus.status === "ready") setDbReady(true);
    if (dbInitStatus.status === "failed")
      setDbError(dbInitStatus.error?.message ?? "db init failed.");
  }, [dbInitStatus]);

  useEffect(() => {
    let unlistenReady: UnlistenFn | null = null;
    let unlistenError: UnlistenFn | null = null;

    (async () => {
      debugPrinter?.log("database initialization listen start!");
      [unlistenReady, unlistenError] =
        await backend.listenDatabaseInitialization(
          () => setDbReady(true),
          (e) => setDbError(String(e)),
        );
    })();

    return () => {
      unlistenReady?.();
      unlistenError?.();
      debugPrinter?.log("database initialization listen finished!");
    };
  }, []);

  return [dbReady, dbError];
}
