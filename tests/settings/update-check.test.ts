import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { parseUpdateStatus } from "../../src/settings/update-check.ts";

// Tests
describe("update check status", () => {
  test("reads a newer release while the check is on", () => {
    const url = "https://github.com/TripleT3005/StreamXtras/releases/tag/v9.0.0";
    assert.deepEqual(parseUpdateStatus({ current: "1.0.0", enabled: true, available: true, version: "9.0.0", url }), {
      isEnabled: true,
      release: { version: "9.0.0", url },
    });
  });

  test("shows no release when none is available or the check is off", () => {
    assert.deepEqual(parseUpdateStatus({ current: "1.0.0", enabled: true, available: false, version: null, url: null }), { isEnabled: true, release: null });
    assert.deepEqual(parseUpdateStatus({ current: "1.0.0", enabled: false, available: false, version: null, url: null }), { isEnabled: false, release: null });
  });

  test("ignores answers without the setting", () => {
    assert.equal(parseUpdateStatus({ current: "1.0.0", available: true, version: "9.0.0", url: "x" }), null);
    assert.equal(parseUpdateStatus(null), null);
  });
});
