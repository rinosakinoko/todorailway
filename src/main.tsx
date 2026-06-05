import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";

export interface AppConfig {
  querySqlite?: (sql: string, params: any[]) => Promise<any>;
}

export function bootstrapApp(config: AppConfig) {
  // Rust(wasm-bindgen)から呼ばれるグローバル関数を登録
  if (config.querySqlite) {
    (window as any).querySqlite = config.querySqlite;
  }
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
