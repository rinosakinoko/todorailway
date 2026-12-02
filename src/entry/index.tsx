import ReactDOM from "react-dom/client";
import App from "../App";
import "../i18n";
import React from "react";
import { TodorailwayBackend, TodorailwayBackendProvider } from "../backend";

// アプリのエントリーポイント。プラットフォームごとに異なるappConfigを渡してbootstrapする

export function bootstrapApp(config: AppConfig) {
  // Rust(wasm-bindgen)から呼ばれるグローバル関数を登録
  if (config.querySqlite) {
    (
      window as Window & {
        querySqlite?: AppConfig["querySqlite"];
      }
    ).querySqlite = config.querySqlite;
  }

  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>
      <TodorailwayBackendProvider backend={config.backend}>
        <App />
      </TodorailwayBackendProvider>
    </React.StrictMode>,
  );
}

export interface AppConfig {
  querySqlite?: (sql: string, params: unknown[]) => Promise<unknown>;
  backend: TodorailwayBackend;
}
