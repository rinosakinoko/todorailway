import { UnlistenFn } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { useBackend } from "../BackendContext";

export default function useDatabaseInitInfo(): [boolean, string | null] {
  const [dbReady, setDbReady] = useState(false);
  const [dbError, setDbError] = useState<string | null>(null);
  const backend = useBackend();

  useEffect(() => {
    let unlistenReady: UnlistenFn | null = null;
    let unlistenError: UnlistenFn | null = null;

    (async () => {
      [unlistenReady, unlistenError] =
        await backend.listenDatabaseInitialization(
          () => setDbReady(true),
          (e) => setDbError(String(e)),
        );
    })();

    return () => {
      unlistenReady?.();
      unlistenError?.();
    };
  }, []);

  return [dbReady, dbError];
}
