import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import "./App.css";
import MainFrame from "./MainFrame";

/*
学習メモ：
QueryClient はアプリ起動時に1回だけ生成
その 同じインスタンスを QueryClientProvider に渡す
子孫コンポーネントは useQueryClient() で取得
*/
const queryClient = new QueryClient();

function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <MainFrame />
    </QueryClientProvider>
  );
}

export default App;
