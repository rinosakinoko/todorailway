import { ReactQueryDevtools } from "@tanstack/react-query-devtools";
import { ToastContainer } from "react-toastify";
import Pages from "./pages";
import { ErrorBoundary, FallbackProps } from "react-error-boundary";
import Modal from "react-modal";

Modal.setAppElement("#root");

export default function App() {
  return (
    <>
      <ErrorBoundary FallbackComponent={ErrorFallback}>
        <Pages />
        <ToastContainer />
      </ErrorBoundary>
      {/* <ReactQueryDevtools initialIsOpen={false} /> */}
    </>
  );
}

function ErrorFallback({ error, resetErrorBoundary }: FallbackProps) {
  return (
    <div role="alert">
      <p>Something went wrong:</p>
      <pre>{JSON.stringify(error)}</pre>
      <button onClick={resetErrorBoundary}>Click here to try again</button>
    </div>
  );
}
