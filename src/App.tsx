import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { ReactQueryDevtools } from "@tanstack/react-query-devtools";
import { TodorailwayBackendProvider } from "./logic/BackendContext";
import { Dispatch, JSX, SetStateAction, useState } from "react";
import { HomeDisplay } from "./displays/Home/Display";
import { RunDisplay } from "./displays/Run/Display";
import useDatabaseInitInfo from "./logic/useDatabaseInitInfo/useDatabaseInitInfo";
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
        <Display />
        <ReactQueryDevtools initialIsOpen={false} />
      </QueryClientProvider>
    </TodorailwayBackendProvider>
  );
}

type DisplayType = "home" | "run";
type DisplayComponents = Record<DisplayType, JSX.Element>;
const displayComponents: DisplayComponents = {
  home: <HomeDisplay />,
  run: <RunDisplay />,
};

function Display() {
  const [currentDisplay, setCurrentDisplay] = useState<JSX.Element>(
    displayComponents.home,
  );

  const { isReady, isFailed, errorMessage, isLoading } = useDatabaseInitInfo();
  if (isFailed) {
    return (
      <main>
        <p>Error initializing database</p>
        <p>{errorMessage}</p>
      </main>
    );
  }

  if (!isReady)
    return (
      <main>
        <p>{isLoading ? "Initializing database..." : "Database not ready"}</p>
      </main>
    );

  return (
    <main className="container">
      <DisplayToggleButtons
        displays={displayComponents}
        displaySetter={setCurrentDisplay}
      />
      <div>{currentDisplay}</div>
    </main>
  );
}

function DisplayToggleButtons({
  displays,
  displaySetter,
}: {
  displays: DisplayComponents;
  displaySetter: Dispatch<SetStateAction<JSX.Element>>;
}) {
  return (
    <>
      {Object.keys(displays).map((displayType) => (
        <button
          key={displayType}
          type="button"
          onClick={() => displaySetter(displays[displayType as DisplayType])}
        >
          {displayType}
        </button>
      ))}
    </>
  );
}
