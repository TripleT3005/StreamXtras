import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { requestErrorText } from "../../src/settings/request-error-text.ts";
import { CompanionError, HttpStatusError, UnexpectedAnswerError } from "../../src/shared/http.ts";
import { setTexts } from "../../src/shared/i18n.ts";

// Tests
describe("request error texts", () => {
  test("show failed requests in the page language", () => {
    setTexts([
      ["request.status", "Die Companion-App hat mit Fehler {status} geantwortet."],
      ["request.unexpected_answer", "Die Companion-App hat eine unerwartete Antwort geschickt."],
    ]);
    assert.equal(requestErrorText(new HttpStatusError(500)), "Die Companion-App hat mit Fehler 500 geantwortet.");
    assert.equal(requestErrorText(new CompanionError(409, "somethingNew", {})), "Die Companion-App hat mit Fehler 409 geantwortet.");
    assert.equal(requestErrorText(new UnexpectedAnswerError()), "Die Companion-App hat eine unerwartete Antwort geschickt.");
  });

  test("keep the message of other errors", () => {
    assert.equal(requestErrorText(new TypeError("Failed to fetch")), "Failed to fetch");
    assert.equal(requestErrorText("timeout"), "timeout");
  });
});
