import { ReactQueryDevtools } from "@tanstack/react-query-devtools";
import { ToastContainer } from "react-toastify";
import Pages from "./pages";

export default function App() {
  return (
    <>
      <Pages />
      <ToastContainer />
      <ReactQueryDevtools initialIsOpen={false} />
    </>
  );
}
