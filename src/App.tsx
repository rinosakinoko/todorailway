import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { ReactQueryDevtools } from "@tanstack/react-query-devtools";

import { TodorailwayBackendProvider } from "./api/BackendContext";
import Pages from "./pages";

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
        <Pages />
        <ReactQueryDevtools initialIsOpen={false} />
      </QueryClientProvider>
    </TodorailwayBackendProvider>
  );
}
