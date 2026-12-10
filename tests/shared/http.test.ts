import assert from "node:assert/strict";
import { afterEach, describe, test } from "node:test";
import { CompanionError, getLocalJson, HttpStatusError, putJson } from "../../src/shared/http.ts";

// Fake fetch
const originalFetch = globalThis.fetch;
const requests: { url: string; init: RequestInit | undefined }[] = [];

function answerWith(response: Response): void {
  globalThis.fetch = (input: string | URL | Request, init?: RequestInit): Promise<Response> => {
    requests.push({ url: String(input), init });
    return Promise.resolve(response);
  };
}

afterEach(() => {
  globalThis.fetch = originalFetch;
  requests.length = 0;
});

// Tests
describe("companion requests", () => {
  test("reads JSON and falls back to null for failed answers", async () => {
    answerWith(Response.json({ version: "1.0.0" }));
    assert.deepEqual(await getLocalJson("/api/health"), { version: "1.0.0" });
    assert.equal(requests[0]?.init?.cache, "no-store");

    answerWith(new Response("broken", { status: 500 }));
    assert.equal(await getLocalJson("/api/health"), null);
  });

  test("puts JSON and returns the answer", async () => {
    answerWith(Response.json({ paused: true }));
    const response = await putJson("/api/alerts/control", { action: "pause" });
    assert.deepEqual(await response.json(), { paused: true });
    assert.equal(requests[0]?.init?.method, "PUT");
    assert.equal(requests[0]?.init?.body, '{"action":"pause"}');
    assert.deepEqual(requests[0]?.init?.headers, { "Content-Type": "application/json" });
  });

  test("throws with the status, or with the code the companion app names", async () => {
    answerWith(new Response("Forbidden", { status: 403 }));
    await assert.rejects(
      putJson("/api/language", {}),
      (error: unknown) => !(error instanceof CompanionError) && error instanceof HttpStatusError && error.status === 403 && error.message === "HTTP 403",
    );

    answerWith(Response.json({ error: "noAlertToReplay" }, { status: 409 }));
    await assert.rejects(
      putJson("/api/alerts/control", { action: "replay" }),
      (error: unknown) => error instanceof CompanionError && error instanceof HttpStatusError && error.status === 409 && error.code === "noAlertToReplay",
    );
  });

  test("passes the abort signal on", async () => {
    answerWith(new Response("audio"));
    const controller = new AbortController();
    await putJson("/api/tts", { text: "Hi" }, controller.signal);
    assert.equal(requests[0]?.init?.signal, controller.signal);
  });
});
