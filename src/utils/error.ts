import { ApiError } from "../bindings/contracts";
import { debugPrinter } from "../devtools/debugPrinter";

export function toApiError(err: unknown): ApiError {
  if (isApiError(err)) return err;
  debugPrinter?.error("Unexpected error format:", err);
  return {
    tdr_api_error_type: "API_CONNECTION",
    message: "An unexpected error occurred.",
    details: typeof err === "string" ? err : JSON.stringify(err),
  };
}

const isApiError = (err: unknown): err is ApiError => {
  if (typeof err !== "object") return false;
  if (err === null) return false;
  return (
    "tdr_api_error_type" in err &&
    typeof (err as any).tdr_api_error_type === "string"
  );
};
