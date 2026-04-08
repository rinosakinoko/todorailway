import { ApiError } from "../bindings/contracts";

export default function apiClientError(
  message: string,
  details?: string,
): ApiError {
  return { tdr_api_error_type: "CLIENT", message, details: details ?? null };
}
