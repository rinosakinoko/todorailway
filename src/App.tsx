import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { ReactQueryDevtools } from "@tanstack/react-query-devtools";

import { TodorailwayBackendProvider } from "./api/BackendContext";
import { Route, Routes } from "react-router";
import Home from "./pages/Home";
import Run from "./pages/Run";

/*
学習メモ：
QueryClient はアプリ起動時に1回だけ生成
その 同じインスタンスを QueryClientProvider に渡す
子孫コンポーネントは useQueryClient() で取得
*/
const queryClient = new QueryClient();

export default function App() {
  return (
    <TodorailwayBackendProvider>
      <QueryClientProvider client={queryClient}>
        <Routes>
          <Route index element={<Home />} />
          <Route path="run" element={<Run />} />
          <Route path="edit" element={<p>Not implemented</p>} />
          <Route path="settings" element={<p>Not implemented</p>} />
        </Routes>
        <ReactQueryDevtools initialIsOpen={false} />
      </QueryClientProvider>
    </TodorailwayBackendProvider>
  );
}
