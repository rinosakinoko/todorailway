// import { CoreError } from "./bindings/error";

// export type Result<T> =
//   | { status: "success"; data: T }
//   | { status: "coreError"; error: CoreError }
//   | { status: "otherError"; error: unknown };

// export const isCoreError = (err: unknown): err is CoreError => {
//   // まず err が null ではないオブジェクトであることを確認
//   if (typeof err !== "object" || err === null) return false;

//   return "todorailway_core_error_type" in err;
// };

// export const errorToResult = <_>(err: unknown): Result<_> => {
//   if (isCoreError(err)) {
//     return { status: "coreError", error: err };
//   } else {
//     return { status: "otherError", error: err };
//   }
// };
