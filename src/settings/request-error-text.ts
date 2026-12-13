import { HttpStatusError, UnexpectedAnswerError } from "../shared/http.ts";
import { t } from "../shared/i18n.ts";

// Texts
export function requestErrorText(error: unknown): string {
  if (error instanceof UnexpectedAnswerError) {
    return t("request.unexpected_answer");
  }
  if (error instanceof HttpStatusError) {
    return t("request.status", { status: error.status });
  }
  return error instanceof Error ? error.message : String(error);
}
