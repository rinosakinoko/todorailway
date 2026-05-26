import React, { createContext, useContext, useMemo } from "react";
import { DeepReadonly } from "../utils/customUtilityTypes";
import { TauriBackend } from "./TauriBackend";
import { TodorailwayBackend } from "./todorailwayBackend";

// import { WebBackend } from "../api/WebBackend";

const BackendContext = createContext<DeepReadonly<TodorailwayBackend> | null>(
  null,
);

export function TodorailwayBackendProvider({
  children,
  customBackend,
}: {
  children: React.ReactNode;
  customBackend?: TodorailwayBackend; // テストやStorybook用に外から注入可能
}) {
  const backend = useMemo(() => {
    if (customBackend) return customBackend;

    // 環境判定して差し替え（いったんTauri固定でOK）
    // const isTauri = !!(window as any).__TAURI_INTERNALS__;
    // return isTauri ? new TauriBackend() : new WebBackend();
    return new TauriBackend();
  }, [customBackend]);

  return (
    <BackendContext.Provider value={backend}>
      {children}
    </BackendContext.Provider>
  );
}

export const useBackend = (): DeepReadonly<TodorailwayBackend> => {
  const backend = useContext(BackendContext);
  if (!backend)
    throw new Error(
      "useBackend must be used within TodorailwayBackendProvider",
    );
  return backend;
};
