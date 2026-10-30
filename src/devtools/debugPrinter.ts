// logger.ts

// あらかじめ、`npm install -D @types/node`
// を用いて、Node.jsの型定義をインストールしておかないと、processは使用できない点に注意！
const isDev = process.env.NODE_ENV === "development";

class DebugPrinter {
  constructor() {}

  debug(...data: Parameters<typeof console.debug>) {
    console.debug("[DEBUG]", ...data);
  }
  info(...data: Parameters<typeof console.info>) {
    console.info("[INFO]", ...data);
  }
  log(...data: Parameters<typeof console.log>) {
    console.log("[LOG]", ...data);
  }
  warn(...data: Parameters<typeof console.warn>) {
    console.warn("[WARN]", ...data);
  }
  error(...data: Parameters<typeof console.error>) {
    console.error("[ERROR]", ...data);
  }
  dir(data: Parameters<typeof console.dir>[0]) {
    console.dir(data);
  }
  table(data: Parameters<typeof console.table>[0]) {
    console.table(data);
  }
}

export const debugPrinter = isDev ? new DebugPrinter() : null;
