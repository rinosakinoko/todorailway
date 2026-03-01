import { invoke } from "@tauri-apps/api/core";

// 実行環境がTauri（デスクトップ）かどうかを判定
const isTauri = !!(window as any).__TAURI_INTERNALS__;

export const apiClient = {
  async execute<T>(command: string, args?: Record<string, any>): Promise<T> {
    if (isTauri) {
      // デスクトップ版：Rustのコマンドを呼び出す
      return await invoke<T>(command, args);
    } else {
      // Web版：将来的に fetch API 等でサーバーにリクエストを送る
      console.log(`Web API Call: ${command}`, args);
      // const response = await fetch(`/api/${command}`, { ... });
      // return response.json();
      throw new Error("Web API is not implemented yet.");
    }
  },
};
