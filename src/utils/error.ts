import { ApiError, OperationInfo } from "../bindings/contracts";
import { debugPrinter } from "../devtools/debugPrinter";

export function toApiError(err: unknown): ApiError {
  if (isApiError(err)) return err;
  debugPrinter?.error("Unexpected error format:", err);
  return {
    tdr_api_error_type: "API_CONNECTION",
    message: "Something went wron.",
    details: typeof err === "string" ? err : JSON.stringify(err),
  };
}

export type ApiResult =
  | { ok: true; info: OperationInfo }
  | { ok: false; error: ApiError };

export function intoOkApiResult(info: OperationInfo): ApiResult {
  return { ok: true, info };
}
export function intoErrApiResult(error: ApiError): ApiResult {
  return { ok: false, error };
}

export async function intoApiResult(
  promise: Promise<OperationInfo>,
): Promise<ApiResult> {
  return promise
    .then((info) => intoOkApiResult(info))
    .catch((err) => intoErrApiResult(toApiError(err)));
}

const isApiError = (err: unknown): err is ApiError => {
  if (typeof err !== "object") return false;
  if (err === null) return false;
  return (
    "tdr_api_error_type" in err &&
    typeof (err as any).tdr_api_error_type === "string"
  );
};
