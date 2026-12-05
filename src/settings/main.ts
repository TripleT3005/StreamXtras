import { type LanguageStatus, loadLanguage, saveLanguage, t, translatePage } from "../shared/i18n.ts";
import { isRecord } from "../shared/json.ts";
import { getElement } from "./elements.ts";
import { MediaLibrary } from "./media-library.ts";
import type { OverlayEditor } from "./overlay-editor.ts";
import { setupOverlayEditors } from "./overlay-editors.ts";
import { setupTwitchAccount } from "./twitch-account.ts";

// Constants
const tabNames = ["chatbox", "alertbox", "goals", "recent", "topemotes"] as const;
const channelFieldIds = ["chatbox-channel", "topemotes-channel"];

// State
const editors = new Map<string, OverlayEditor>();
let ownChannel: string | null = null;

// Version
async function showVersion(): Promise<void> {
  const target = getElement("version", HTMLParagraphElement);
  try {
    const data: unknown = await (await fetch("/api/health", { cache: "no-store" })).json();
    if (isRecord(data) && typeof data["version"] === "string") {
      target.textContent = t("page.version", { version: data["version"] });
    }
  } catch {
    target.textContent = t("page.unreachable");
  }
}

async function showUpdate(): Promise<void> {
  const link = getElement("update-link", HTMLAnchorElement);
  try {
    const data: unknown = await (await fetch("/api/update", { cache: "no-store" })).json();
    if (isRecord(data) && data["available"] === true && typeof data["version"] === "string" && typeof data["url"] === "string") {
      link.href = data["url"];
      link.textContent = t("page.update", { version: data["version"] });
      link.hidden = false;
    }
  } catch {
    link.hidden = true;
  }
}

// Language
function setupLanguage(status: LanguageStatus | null): void {
  const select = getElement("language", HTMLSelectElement);
  if (status === null) {
    select.parentElement?.setAttribute("hidden", "");
    return;
  }
  const nameOf = (code: string): string => status.languages.find((language) => language.code === code)?.name ?? code;
  const options = (category: string): HTMLOptionElement[] =>
    status.languages.filter((language) => language.category === category).map((language) => new Option(language.name, language.code));
  const group = (label: string, category: string): HTMLOptGroupElement[] => {
    const children = options(category);
    if (children.length === 0) {
      return [];
    }
    const element = document.createElement("optgroup");
    element.label = t(label);
    element.append(...children);
    return [element];
  };
  select.replaceChildren(
    new Option(t("page.language.automatic", { language: nameOf(status.automatic) }), ""),
    ...options("standard"),
    ...group("page.language.dialects", "dialect"),
    ...group("page.language.fun", "fun"),
  );
  select.value = status.preference ?? "";
  select.title = t("page.language.hint");
  select.addEventListener("change", () => {
    select.disabled = true;
    saveLanguage(select.value === "" ? null : select.value).then(
      () => location.reload(),
      () => {
        select.disabled = false;
        select.value = status.preference ?? "";
      },
    );
  });
}

// Tabs
function setupTabs(): void {
  const tabs = [...document.querySelectorAll<HTMLButtonElement>('[role="tab"]')];
  const activate = (name: string, updateHash: boolean): void => {
    const active = tabNames.find((tab) => tab === name) ?? tabNames[0];
    for (const tab of tabs) {
      const isActive = tab.dataset["tab"] === active;
      tab.setAttribute("aria-selected", String(isActive));
      tab.tabIndex = isActive ? 0 : -1;
      const panel = document.getElementById(tab.getAttribute("aria-controls") ?? "");
      if (panel !== null) {
        panel.hidden = !isActive;
      }
    }
    if (updateHash) {
      history.replaceState(null, "", `#${active}`);
    }
    editors.get(active)?.refreshPreview();
  };
  for (const tab of tabs) {
    tab.addEventListener("click", () => activate(tab.dataset["tab"] ?? "", true));
    tab.addEventListener("keydown", (event) => {
      if (event.key !== "ArrowRight" && event.key !== "ArrowLeft") {
        return;
      }
      const index = tabs.indexOf(tab);
      const next = tabs[(index + (event.key === "ArrowRight" ? 1 : tabs.length - 1)) % tabs.length];
      next?.focus();
      next?.click();
    });
  }
  activate(location.hash.slice(1), false);
}

function fillOwnChannel(): void {
  if (ownChannel === null) {
    return;
  }
  for (const id of channelFieldIds) {
    const input = document.getElementById(id);
    if (input instanceof HTMLInputElement && input.value.trim() === "") {
      input.value = ownChannel;
      input.dispatchEvent(new Event("input", { bubbles: true }));
    }
  }
}

// Startup
async function start(): Promise<void> {
  setupLanguage(await loadLanguage());
  translatePage();
  setupTabs();
  const diagnostics = getElement("diagnostics-link", HTMLAnchorElement);
  setupTwitchAccount(getElement("twitch-account", HTMLDivElement), (login) => {
    diagnostics.href = login === null ? "../diagnostics/" : `../diagnostics/?channel=${encodeURIComponent(login)}`;
    ownChannel = login;
    fillOwnChannel();
  });
  void showVersion();
  void showUpdate();
  const media = new MediaLibrary();
  await media.refresh().catch(() => undefined);
  await setupOverlayEditors(media, editors);
  fillOwnChannel();
}

void start();
