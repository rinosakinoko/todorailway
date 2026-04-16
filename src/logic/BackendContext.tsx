import React, { createContext, useContext, useMemo } from "react";
import { TodorailwayBackend } from "../api/todorailwayBackend";
import { TauriBackend } from "../api/TauriBackend";
import { DeepReadonly } from "../utils/customUtilityTypes";
// import { WebBackend } from "../api/WebBackend";

const BackendContext = createContext<DeepReadonly<TodorailwayBackend> | null>(
  null,
);

export function TodorailwayBackendProvider({
  children,
  backend,
}: {
  children: React.ReactNode;
  backend?: TodorailwayBackend; // テストやStorybook用に外から注入可能
}) {
  const value = useMemo(() => {
    if (backend) return backend;

    // 環境判定して差し替え（いったんTauri固定でOK）
    // const isTauri = !!(window as any).__TAURI_INTERNALS__;
    // return isTauri ? new TauriBackend() : new WebBackend();
    return new TauriBackend();
  }, [backend]);

  return (
    <BackendContext.Provider value={value}>{children}</BackendContext.Provider>
  );
}

export function useBackend(): DeepReadonly<TodorailwayBackend> {
  const backend = useContext(BackendContext);
  if (!backend)
    throw new Error(
      "useBackend must be used within TodorailwayBackendProvider",
    );
  return backend;
}
