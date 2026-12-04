import { bttvProvider } from "../shared/emotes/bttv.ts";
import type { EmoteProvider } from "../shared/emotes/emote.ts";
import { ffzProvider } from "../shared/emotes/ffz.ts";
import { sevenTvProvider } from "../shared/emotes/seven-tv.ts";
import { fetchJson } from "../shared/http.ts";
import { loadLanguage, t, translatePage } from "../shared/i18n.ts";
import { isRecord } from "../shared/json.ts";
import { twitchChatUrl } from "../shared/twitch/twitch-chat-source.ts";

// Types
interface Check {
  readonly label: string;
  readonly run: () => Promise<string>;
}

// Constants
const requestTimeoutMs = 10_000;

// Checks
const parameters = new URLSearchParams(location.search);
const channel = parameters.get("channel")?.trim().toLowerCase() ?? "";

const checks: readonly Check[] = [
  { label: "diagnostics.modules", run: async () => t("diagnostics.loaded") },
  { label: "diagnostics.location", run: async () => location.href },
  { label: "diagnostics.parameters", run: async () => describeParameters() },
  { label: "diagnostics.local_json", run: async () => describeLocalJson() },
  { label: "7TV API", run: async () => countGlobalEmotes(sevenTvProvider) },
  { label: "BetterTTV API", run: async () => countGlobalEmotes(bttvProvider) },
  { label: "FrankerFaceZ API", run: async () => countGlobalEmotes(ffzProvider) },
  { label: "diagnostics.chat", run: () => connectToTwitchChat() },
];

function describeParameters(): string {
  const entries = [...parameters.entries()];
  if (entries.length === 0) {
    throw new Error(t("diagnostics.no_parameters"));
  }
  return entries.map(([key, value]) => `${key}=${value}`).join(", ");
}

async function describeLocalJson(): Promise<string> {
  const data = await fetchJson(new URL("probe.json", location.href).href, requestTimeoutMs);
  if (!isRecord(data) || data["ok"] !== true) {
    throw new Error(t("diagnostics.unexpected"));
  }
  return t("diagnostics.readable");
}

async function countGlobalEmotes(provider: EmoteProvider): Promise<string> {
  return describeCount(await provider.loadGlobal());
}

function connectToTwitchChat(): Promise<string> {
  return new Promise((resolve, reject) => {
    const socket = new WebSocket(twitchChatUrl);
    const finish = (action: () => void): void => {
      clearTimeout(timeout);
      socket.close();
      action();
    };
    const timeout = setTimeout(() => finish(() => reject(new Error(t("diagnostics.timed_out")))), requestTimeoutMs);

    socket.addEventListener("open", () => {
      socket.send("CAP REQ :twitch.tv/tags twitch.tv/commands");
      socket.send(`NICK justinfan${Math.floor(Math.random() * 90_000) + 10_000}`);
    });

    socket.addEventListener("message", (event: MessageEvent<unknown>) => {
      if (typeof event.data !== "string") {
        return;
      }
      for (const line of event.data.split("\r\n")) {
        if (line.startsWith("PING")) {
          socket.send(line.replace("PING", "PONG"));
        } else if (line.includes(" 001 ")) {
          if (channel === "") {
            finish(() => resolve(t("diagnostics.connected")));
            return;
          }
          socket.send(`JOIN #${channel}`);
        } else if (line.includes(" ROOMSTATE ")) {
          const roomId = /(?:^@|;)room-id=(\d+)/.exec(line)?.[1];
          if (roomId !== undefined) {
            finish(() => resolve(t("diagnostics.joined", { channel, room: roomId })));
            return;
          }
        }
      }
    });

    socket.addEventListener("error", () => finish(() => reject(new Error(t("diagnostics.connection_failed")))));
  });
}

// Helpers
function describeCount(value: unknown): string {
  if (!Array.isArray(value) || value.length === 0) {
    throw new Error(t("diagnostics.no_emotes"));
  }
  return t("diagnostics.emotes", { count: value.length });
}

function describeError(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

// Rendering
function renderCheck(list: HTMLElement, check: Check): void {
  const item = document.createElement("li");
  const label = document.createElement("span");
  const result = document.createElement("span");
  label.className = "label";
  result.className = "result";
  label.textContent = t(check.label);
  result.textContent = t("diagnostics.running");
  item.className = "pending";
  item.append(label, result);
  list.append(item);

  check.run().then(
    (message) => {
      item.className = "ok";
      result.textContent = message;
    },
    (error: unknown) => {
      item.className = "failed";
      result.textContent = describeError(error);
    },
  );
}

// Startup
async function start(): Promise<void> {
  await loadLanguage();
  translatePage();
  const resultList = document.getElementById("results");
  if (resultList !== null) {
    resultList.replaceChildren();
    for (const check of checks) {
      renderCheck(resultList, check);
    }
  }
}

void start();
