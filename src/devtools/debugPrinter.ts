// logger.ts

// あらかじめ、`npm install -D @types/node`
// を用いて、Node.jsの型定義をインストールしておかないと、processは使用できない点に注意！
const isDev = process.env.NODE_ENV === "development";

// export const debugPrinter = (...args: any[]) => {
//   if (isDev) {
//     console.log("[DEBUG]", ...args);
//   }
// };

class DebugPrinter {
  constructor() {}

  debug(...data: any[]) {
    console.debug("[DEBUG]", ...data);
  }
  info(...data: any[]) {
    console.info("[DEBUG]", ...data);
  }
  log(...data: any[]) {
    console.log("[DEBUG]", ...data);
  }
  warn(...data: any[]) {
    console.warn("[DEBUG]", ...data);
  }
  error(...data: any[]) {
    console.error("[DEBUG]", ...data);
  }
  dir(data: any) {
    console.dir(data);
  }
  table(data: any) {
    console.table(data);
  }
}

export const debugPrinter = isDev ? new DebugPrinter() : null;
