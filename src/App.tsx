import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import "./App.css";
import MainFrame from "./MainFrame";

const queryClient = new QueryClient();

function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <MainFrame />
    </QueryClientProvider>
  );
}

export default App;
