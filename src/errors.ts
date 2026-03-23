import { ApiError } from "./bindings/api_error";

export type Result<T> =
  | { status: "success"; data: T }
  | { status: "apiError"; error: ApiError }
  | { status: "otherError"; error: unknown };

export const isApiError = (err: unknown): err is ApiError => {
  // まず err が null ではないオブジェクトであることを確認
  if (typeof err !== "object" || err === null) return false;

  return "tdr_api_error_type" in err;
};

export const errorToResult = <_>(err: unknown): Result<_> => {
  if (isApiError(err)) {
    return { status: "apiError", error: err };
  } else {
    return { status: "otherError", error: err };
  }
};
