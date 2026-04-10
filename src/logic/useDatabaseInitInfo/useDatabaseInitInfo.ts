import { UnlistenFn } from "@tauri-apps/api/event";
import { useEffect, useRef, useState } from "react";
import { useBackend } from "../BackendContext";

import useDatabaseInitStatusPolling from "./module/usePolling";
import { debugPrinter } from "../../devtools/debugPrinter";
export default function useDatabaseInitInfo(): [boolean, string | null] {
  const [dbReady, setDbReady] = useState(false);
  const [dbError, setDbError] = useState<string | null>(null);

  const backend = useBackend();
  const dbInitStatus = useDatabaseInitStatusPolling();

  // unlistenを保持
  const unlistenRef = useRef<{ ready?: UnlistenFn; error?: UnlistenFn }>({});

  // data から派生
  useEffect(() => {
    if (!dbInitStatus) return;
    debugPrinter?.log("db init polling result returned!");
    if (dbInitStatus.status === "ready") setDbReady(true);
    if (dbInitStatus.status === "failed")
      setDbError(dbInitStatus.error?.message ?? "db init failed.");
  }, [dbInitStatus]);

  // listen開始
  useEffect(() => {
    let cancelled = false;

    (async () => {
      debugPrinter?.log("db init event listen start!");
      const [unlistenReady, unlistenError] =
        await backend.listenDatabaseInitialization(
          () => {
            debugPrinter?.log("db init event returned! Ok");
            setDbReady(true);
          },
          (e) => {
            debugPrinter?.error("db init event returned! Error");
            setDbError(String(e));
          },
        );

      if (cancelled) {
        unlistenReady?.();
        unlistenError?.();
        return;
      }

      unlistenRef.current = {
        ready: unlistenReady ?? undefined,
        error: unlistenError ?? undefined,
      };
    })();

    return () => {
      debugPrinter?.log("db init event unlistend. the component dropped");
      cancelled = true;
      unlistenRef.current.ready?.();
      unlistenRef.current.error?.();
    };
  }, [backend]);

  // ready/failedになったら手動で解除（ここがポイント）
  useEffect(() => {
    if (!dbReady && !dbError) return;
    debugPrinter?.log("db init event unlistend. polling succeeded!");
    unlistenRef.current.ready?.();
    unlistenRef.current.error?.();
    unlistenRef.current = {};
  }, [dbReady, dbError]);

  return [dbReady, dbError];
}
