import assert from "node:assert/strict";
import { afterEach, describe, test } from "node:test";
import { subscribeToTwitchStatus, type TwitchStatus } from "../../src/settings/twitch-account.ts";
import { type AlertControlStatus, subscribeToAlertControl } from "../../src/shared/alert-control.ts";
import { onCompanionReconnect, subscribeToCompanionEvent } from "../../src/shared/companion-events.ts";
import { type ConfigSource, subscribeToSettings } from "../../src/shared/config.ts";
import { type StreamStats, subscribeToStats } from "../../src/shared/stats.ts";

// Fake WebSocket
class FakeWebSocket {
  static latest: FakeWebSocket | null = null;
  readonly url: string;
  readonly #listeners = new Map<string, ((event: { data?: unknown }) => void)[]>();

  constructor(url: string) {
    this.url = url;
    FakeWebSocket.latest = this;
  }

  addEventListener(name: string, listener: (event: { data?: unknown }) => void): void {
    this.#listeners.set(name, [...(this.#listeners.get(name) ?? []), listener]);
  }

  fire(name: string, data?: unknown): void {
    for (const listener of this.#listeners.get(name) ?? []) {
      listener({ data });
    }
  }

  emit(event: string, data: unknown): void {
    this.fire("message", JSON.stringify({ event, data }));
  }

  // Closes the connection and runs the reconnect the module schedules, then opens the new one.
  reconnect(): void {
    const delays: number[] = [];
    const retries: (() => void)[] = [];
    const originalSetTimeout = globalThis.setTimeout;
    globalThis.setTimeout = ((callback: () => void, delay: number) => {
      delays.push(delay);
      retries.push(callback);
      return 0;
    }) as typeof setTimeout;
    try {
      this.fire("close");
    } finally {
      globalThis.setTimeout = originalSetTimeout;
    }
    assert.deepEqual(delays, [2000]);
    for (const retry of retries) {
      retry();
    }
    assert.ok(FakeWebSocket.latest !== this);
    FakeWebSocket.latest?.fire("open");
  }
}

globalThis.WebSocket = FakeWebSocket as unknown as typeof WebSocket;
Object.defineProperty(globalThis, "location", { value: { host: "127.0.0.1:47820" }, configurable: true });

function source(): FakeWebSocket {
  assert.ok(FakeWebSocket.latest !== null);
  return FakeWebSocket.latest;
}

// Fake fetch
const originalFetch = globalThis.fetch;
const requests: string[] = [];

function answerWith(response: () => Promise<Response>): void {
  globalThis.fetch = (input: string | URL | Request): Promise<Response> => {
    requests.push(String(input));
    return response();
  };
}

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

const cleanups: (() => void)[] = [];

afterEach(() => {
  globalThis.fetch = originalFetch;
  requests.length = 0;
  for (const cleanup of cleanups.splice(0)) {
    cleanup();
  }
});

// Tests
describe("companion events", () => {
  test("report a reconnect only after the connection was interrupted", () => {
    let reconnects = 0;
    cleanups.push(onCompanionReconnect(() => (reconnects += 1)));
    assert.equal(source().url, "ws://127.0.0.1:47820/api/events");
    source().fire("open");
    assert.equal(reconnects, 0);
    source().reconnect();
    assert.equal(reconnects, 1);
  });

  test("pass event data only to the listeners of that event", () => {
    const received: unknown[] = [];
    cleanups.push(subscribeToCompanionEvent("alert", (data) => received.push(data)));
    source().emit("alert", { type: "follow" });
    source().emit("stats", { followers: 1 });
    source().fire("message", "not JSON");
    source().fire("message", JSON.stringify({ data: "no event name" }));
    assert.deepEqual(received, [{ type: "follow" }]);
  });

  test("fetch the alert control state again after a reconnect", async () => {
    const received: AlertControlStatus[] = [];
    cleanups.push(subscribeToAlertControl((status) => received.push(status)));
    source().emit("alert-control", { paused: true, hasLastAlert: false });
    assert.equal(received.at(-1)?.paused, true);

    answerWith(() => Promise.resolve(Response.json({ paused: false, hasLastAlert: false })));
    source().reconnect();
    await settle();
    assert.deepEqual(requests, ["/api/alerts/control"]);
    assert.equal(received.length, 2);
    assert.equal(received.at(-1)?.paused, false);
  });

  test("drop a fetched state when a newer event arrived first", async () => {
    const received: AlertControlStatus[] = [];
    cleanups.push(subscribeToAlertControl((status) => received.push(status)));
    let answer: (response: Response) => void = () => undefined;
    answerWith(() => new Promise((resolve) => (answer = resolve)));
    source().reconnect();
    source().emit("alert-control", { paused: true, hasLastAlert: true });
    answer(Response.json({ paused: false, hasLastAlert: false }));
    await settle();
    assert.equal(received.length, 1);
    assert.equal(received[0]?.paused, true);
  });

  test("fetch the stream stats again after a reconnect", async () => {
    const received: StreamStats[] = [];
    cleanups.push(subscribeToStats((stats) => received.push(stats)));
    answerWith(() => Promise.resolve(Response.json({ followers: 42 })));
    source().reconnect();
    await settle();
    assert.deepEqual(requests, ["/api/stats"]);
    assert.equal(received.at(-1)?.followers, 42);
  });

  test("fetch the overlay settings again and keep them when the request fails", async () => {
    const received: ConfigSource[] = [];
    cleanups.push(subscribeToSettings("chatbox", (settings) => received.push(settings)));
    source().emit("settings", { overlay: "alertbox", settings: { duration: 5 } });
    assert.equal(received.length, 0);

    answerWith(() => Promise.resolve(Response.json({ maxMessages: 12 })));
    source().reconnect();
    await settle();
    assert.deepEqual(requests, ["/api/overlays/chatbox/settings"]);
    assert.deepEqual(received, [{ maxMessages: 12 }]);

    answerWith(() => Promise.resolve(new Response("broken", { status: 500 })));
    source().reconnect();
    await settle();
    assert.equal(received.length, 1);
  });

  test("fetch the Twitch status again after a reconnect", async () => {
    const received: TwitchStatus[] = [];
    cleanups.push(subscribeToTwitchStatus((status) => received.push(status)));
    source().emit("twitch", { state: "pending", userCode: "ABCD-EFGH", verificationUri: "https://www.twitch.tv/activate", expiresAt: 1 });
    assert.equal(received.at(-1)?.state, "pending");

    answerWith(() => Promise.resolve(Response.json({ state: "loggedIn", login: "example", missingScopes: false })));
    source().reconnect();
    await settle();
    assert.deepEqual(requests, ["/api/twitch"]);
    assert.deepEqual(received.at(-1), { state: "loggedIn", login: "example", missingScopes: false });

    answerWith(() => Promise.reject(new TypeError("Failed to fetch")));
    source().reconnect();
    await settle();
    assert.equal(received.length, 2);
  });
});
