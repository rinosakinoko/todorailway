import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import MainFrame from "./MainFrame";
import { ReactQueryDevtools } from "@tanstack/react-query-devtools";
import { TodorailwayBackendProvider } from "./logic/BackendContext";
/*
学習メモ：
QueryClient はアプリ起動時に1回だけ生成
その 同じインスタンスを QueryClientProvider に渡す
子孫コンポーネントは useQueryClient() で取得
*/
const queryClient = new QueryClient();

function App() {
  return (
    <TodorailwayBackendProvider>
      <QueryClientProvider client={queryClient}>
        <MainFrame />
        <ReactQueryDevtools initialIsOpen={false} />
      </QueryClientProvider>
    </TodorailwayBackendProvider>
  );
}

export default App;
