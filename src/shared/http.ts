// Constants
const defaultTimeoutMs = 10_000;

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
    // A conflict carries a message meant for the user, e.g. "No alert to replay yet".
    throw new Error(response.status === 409 ? await response.text() : `HTTP ${response.status}`);
  }
  return response;
}

// Helpers
export function toHttpsUrl(url: string): string {
  return url.startsWith("//") ? `https:${url}` : url;
}
