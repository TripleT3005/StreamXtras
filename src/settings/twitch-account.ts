import { subscribeToCompanionState } from "../shared/companion-events.ts";
import { getLocalJson, putJson } from "../shared/http.ts";
import { t } from "../shared/i18n.ts";
import { isRecord } from "../shared/json.ts";
import { button } from "./elements.ts";
import { requestErrorText } from "./request-error-text.ts";

// Types
export type TwitchStatus =
  | { readonly state: "notConfigured" }
  | { readonly state: "loggedOut" }
  | { readonly state: "pending"; readonly userCode: string; readonly verificationUri: string; readonly expiresAt: number }
  | { readonly state: "loggedIn"; readonly login: string; readonly missingScopes: boolean }
  | { readonly state: "error"; readonly message: string };

// Constants
const errorTexts = new Map([
  ["codeExpired", "twitch.code_expired"],
  ["loginExpired", "twitch.login_expired"],
  ["loginFailed", "twitch.login_failed"],
  ["unreachable", "twitch.unreachable"],
  ["saveFailed", "twitch.save_failed"],
]);

// Parsing
function parseStatus(data: unknown): TwitchStatus | null {
  if (!isRecord(data)) {
    return null;
  }
  switch (data["state"]) {
    case "notConfigured":
    case "loggedOut":
      return { state: data["state"] };
    case "pending":
      return typeof data["userCode"] === "string" && typeof data["verificationUri"] === "string" && typeof data["expiresAt"] === "number"
        ? { state: "pending", userCode: data["userCode"], verificationUri: data["verificationUri"], expiresAt: data["expiresAt"] }
        : null;
    case "loggedIn":
      return typeof data["login"] === "string" ? { state: "loggedIn", login: data["login"], missingScopes: data["missingScopes"] === true } : null;
    case "error":
      return { state: "error", message: twitchErrorText(data["code"], data["detail"]) };
    default:
      return null;
  }
}

export function twitchErrorText(code: unknown, detail: unknown): string {
  const key = typeof code === "string" ? errorTexts.get(code) : undefined;
  return key === undefined ? t("twitch.unknown_error") : t(key, { detail: typeof detail === "string" ? detail : "" });
}

// Requests
async function fetchStatus(): Promise<TwitchStatus | null> {
  return parseStatus(await getLocalJson("/api/twitch"));
}

export function subscribeToTwitchStatus(listener: (status: TwitchStatus) => void): () => void {
  return subscribeToCompanionState("twitch", parseStatus, () => fetchStatus().catch(() => null), listener);
}

async function sendCommand(command: "login" | "logout"): Promise<TwitchStatus | null> {
  const response = await putJson(`/api/twitch/${command}`, {});
  return parseStatus(await response.json());
}

// View
export function setupTwitchAccount(container: HTMLElement, onLogin: (login: string | null) => void): void {
  let countdown: ReturnType<typeof setInterval> | undefined;
  let busy = false;

  const render = (status: TwitchStatus | null): void => {
    clearInterval(countdown);
    onLogin(status?.state === "loggedIn" ? status.login : null);
    if (status === null) {
      container.replaceChildren(paragraph(t("twitch.no_answer"), "status error"));
      return;
    }
    switch (status.state) {
      case "notConfigured":
        container.replaceChildren(paragraph(t("twitch.not_configured"), "hint"));
        break;
      case "loggedOut":
        container.replaceChildren(
          paragraph(t("twitch.logged_out"), "hint"),
          button(t("twitch.login"), "", () => run("login")),
        );
        break;
      case "error":
        container.replaceChildren(
          paragraph(status.message, "status error"),
          button(t("twitch.login"), "", () => run("login")),
        );
        break;
      case "pending": {
        const code = document.createElement("p");
        code.className = "device-code";
        code.textContent = status.userCode;
        const open = document.createElement("a");
        open.className = "button";
        open.href = status.verificationUri;
        open.target = "_blank";
        open.rel = "noopener noreferrer";
        open.textContent = t("twitch.open");
        const remaining = paragraph("", "hint");
        const updateRemaining = (): void => {
          const seconds = Math.max(0, status.expiresAt - Math.floor(Date.now() / 1000));
          remaining.textContent = t("twitch.valid_for", { time: `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}` });
        };
        updateRemaining();
        countdown = setInterval(updateRemaining, 1000);
        container.replaceChildren(
          paragraph(t("twitch.confirm"), "hint"),
          code,
          open,
          button(t("twitch.cancel"), "secondary", () => run("logout")),
          remaining,
        );
        break;
      }
      case "loggedIn": {
        const elements: HTMLElement[] = [paragraph(t("twitch.logged_in", { login: status.login }), "status ok")];
        if (status.missingScopes) {
          elements.push(
            paragraph(t("twitch.missing_scopes"), "hint"),
            button(t("twitch.login_again"), "", () => run("login")),
          );
        }
        elements.push(button(t("twitch.logout"), "secondary", () => run("logout")));
        container.replaceChildren(...elements);
        break;
      }
    }
  };

  const run = (command: "login" | "logout"): void => {
    if (busy) {
      return;
    }
    busy = true;
    sendCommand(command).then(
      (status) => {
        busy = false;
        render(status);
      },
      (error: unknown) => {
        busy = false;
        render({ state: "error", message: t("twitch.request_failed", { error: requestErrorText(error) }) });
      },
    );
  };

  subscribeToTwitchStatus(render);
  fetchStatus().then(render, () => render(null));
}

// Elements
function paragraph(text: string, className: string): HTMLParagraphElement {
  const element = document.createElement("p");
  element.className = className;
  element.textContent = text;
  return element;
}
