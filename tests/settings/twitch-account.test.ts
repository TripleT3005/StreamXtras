import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { twitchErrorText } from "../../src/settings/twitch-account.ts";
import { setTexts } from "../../src/shared/i18n.ts";

// Tests
describe("Twitch login errors", () => {
  test("shows the text for the code with the detail from the companion app", () => {
    setTexts([
      ["twitch.login_failed", "Anmeldung fehlgeschlagen: {detail}"],
      ["twitch.login_expired", "Die Twitch-Anmeldung ist abgelaufen."],
      ["twitch.unknown_error", "Unbekannter Fehler"],
    ]);
    assert.equal(twitchErrorText("loginFailed", "authorization_denied"), "Anmeldung fehlgeschlagen: authorization_denied");
    assert.equal(twitchErrorText("loginExpired", undefined), "Die Twitch-Anmeldung ist abgelaufen.");
  });

  test("falls back to the unknown error for codes it does not know", () => {
    setTexts([["twitch.unknown_error", "Unbekannter Fehler"]]);
    assert.equal(twitchErrorText("somethingNew", "detail"), "Unbekannter Fehler");
    assert.equal(twitchErrorText(undefined, undefined), "Unbekannter Fehler");
  });
});
