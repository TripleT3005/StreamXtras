import { isRecord } from "./json.ts";

// Constants
const defaultTimeoutMs = 10_000;

// Types
export class HttpStatusError extends Error {
  readonly status: number;

  constructor(status: number, message = `HTTP ${status}`) {
    super(message);
    this.name = "HttpStatusError";
    this.status = status;
  }
}

// The companion app names the reason of a rejected request with a code, e.g.
// {"error":"noAlertToReplay"}, so the page can show it in the user's language.
export class CompanionError extends HttpStatusError {
  readonly code: string;
  readonly details: Readonly<Record<string, unknown>>;

  constructor(status: number, code: string, details: Readonly<Record<string, unknown>>) {
    super(status, `HTTP ${status}: ${code}`);
    this.name = "CompanionError";
    this.code = code;
    this.details = details;
  }
}

export class UnexpectedAnswerError extends Error {
  constructor() {
    super("Unexpected answer from the companion app");
    this.name = "UnexpectedAnswerError";
  }
}

// Requests
export async function fetchJson(url: string, timeoutMs: number = defaultTimeoutMs): Promise<unknown> {
  const response = await fetch(url, {
    referrerPolicy: "no-referrer",
    signal: AbortSignal.timeout(timeoutMs),
  });
  if (response.status === 404) {
    return null;
  }
  if (!response.ok) {
    throw new Error(`HTTP ${response.status} for ${url}`);
  }
  return response.json();
}

// Companion requests
export async function getLocalJson(url: string): Promise<unknown> {
  const response = await fetch(url, { cache: "no-store" });
  return response.ok ? response.json() : null;
}

export async function putJson(url: string, body: unknown, signal?: AbortSignal): Promise<Response> {
  const response = await fetch(url, {
    method: "PUT",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
    ...(signal === undefined ? {} : { signal }),
  });
  if (!response.ok) {
    throw await requestError(response);
  }
  return response;
}

export async function requestError(response: Response): Promise<Error> {
  const data: unknown = await response.json().catch(() => null);
  return isRecord(data) && typeof data["error"] === "string" ? new CompanionError(response.status, data["error"], data) : new HttpStatusError(response.status);
}

// Helpers
export function toHttpsUrl(url: string): string {
  return url.startsWith("//") ? `https:${url}` : url;
}
