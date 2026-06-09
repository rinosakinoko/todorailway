import { ReactQueryDevtools } from "@tanstack/react-query-devtools";

import Pages from "./pages";

export default function App() {
  return (
    <>
      <Pages />
      <ReactQueryDevtools initialIsOpen={false} />
    </>
  );
}
