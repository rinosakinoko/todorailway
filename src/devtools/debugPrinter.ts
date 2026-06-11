// logger.ts

// あらかじめ、`npm install -D @types/node`
// を用いて、Node.jsの型定義をインストールしておかないと、processは使用できない点に注意！
const isDev = process.env.NODE_ENV === "development";

class DebugPrinter {
  constructor() {}

  debug(...data: any[]) {
    console.debug("[DEBUG]", ...data);
  }
  info(...data: any[]) {
    console.info("[INFO]", ...data);
  }
  log(...data: any[]) {
    console.log("[LOG]", ...data);
  }
  warn(...data: any[]) {
    console.warn("[WARN]", ...data);
  }
  error(...data: any[]) {
    console.error("[ERROR]", ...data);
  }
  dir(data: any) {
    console.dir(data);
  }
  table(data: any) {
    console.table(data);
  }
}

export const debugPrinter = isDev ? new DebugPrinter() : null;
