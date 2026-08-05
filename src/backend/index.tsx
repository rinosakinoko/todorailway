import React, { createContext, useContext } from "react";

import { DeepReadonly } from "../utils/customUtilityTypes";
import {
  DispatchCommandForm,
  EditCommandForm,
  OperationCommandForm,
  OperationInfo,
} from "../bindings/contracts";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";

// backendをReact Contextで提供するためのコード
const BackendContext = createContext<DeepReadonly<TodorailwayBackend> | null>(
  null,
);

export const useBackend = (): DeepReadonly<TodorailwayBackend> => {
  const backend = useContext(BackendContext);
  if (!backend)
    throw new Error(
      "useBackend must be used within TodorailwayBackendProvider",
    );
  return backend;
};

export function TodorailwayBackendProvider({
  children,
  backend,
}: {
  children: React.ReactNode;
  backend: TodorailwayBackend;
}) {
  /*
学習メモ：
QueryClient はアプリ起動時に1回だけ生成
その 同じインスタンスを QueryClientProvider に渡す
子孫コンポーネントは useQueryClient() で取得
*/
  const queryClient = new QueryClient();
  return (
    <BackendContext.Provider value={backend}>
      <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
    </BackendContext.Provider>
  );
}

export type TodorailwayBackend = {
  applyOperationCommand: (
    command: OperationCommandForm,
  ) => Promise<OperationInfo>;
  applyDispatchCommand: (
    command: DispatchCommandForm,
  ) => Promise<OperationInfo>;
  applyEditCommand: (command: EditCommandForm) => Promise<OperationInfo>;
  getOperationInfo: () => Promise<OperationInfo>;
};
