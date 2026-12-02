import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import path from "path";

const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(async ({ mode }) => {
  // 環境変数で、ビルド時にプラットフォームを切り替えられるようにする
  const platform = process.env.VITE_TARGET_PLATFORM || "tauri";
  console.log(`Building for platform: ${platform}`);

  return {
    plugins: [
      react(),
      {
        name: "html-transform",
        transformIndexHtml(html: string) {
          // 開発モード（development）かつ、特定の条件の時だけスクリプトを挿入
          if (mode === "development") {
            return html.replace(
              "</head>",
              `
              <script src="http://localhost:8097"></script>
              <link rel="stylesheet" href="./src/dev.css" />
              </head>
              `,
            );
          }
          return html;
        },
      },
      tailwindcss(),
    ],

    resolve: {
      alias: {
        "@entry":
          platform === "tauri"
            ? path.resolve(import.meta.dirname, "./src/entry/tauri.ts")
            : path.resolve(import.meta.dirname, "./src/entry/wasm.ts"),
        "@": path.resolve(import.meta.dirname, "./src"),
      },
    },

    // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
    //
    // 1. prevent Vite from obscuring rust errors
    clearScreen: false,
    // 2. tauri expects a fixed port, fail if that port is not available
    server: {
      port: 5173,
      strictPort: true,
      host: host || false, // 起動しないときは、tauri.conf.jsonと、ここにlocalhostではなく、127.0.0.1と記述しよう
      hmr: host
        ? {
            protocol: "ws",
            host,
            port: 1421,
          }
        : undefined,
      watch: {
        // 3. tell Vite to ignore watching `src-tauri`
        ignored: ["**/src-tauri/**"],
      },
    },
    base: "./",
    build: {
      outDir: "./dist", // tauri.conf.jsonのfrontendDistと一致させること。
    },
  };
});

/* 学習メモ *
- `./`と`../`のタイプミスに注意。
- 本番buildは、`cargo build --release`ではなく、`cargo tauri build`を使うこと！
  - そうでないと、npm run buildが実行されずに、フロントエンドがbuildされないから。
*/
