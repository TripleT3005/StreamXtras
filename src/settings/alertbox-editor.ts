import { alertboxOverlayId, alertboxSettings, alertTypeDefinitions, alertTypeForSection } from "../overlays/alertbox/alertbox-config.ts";
import { type AlertAction, type AlertControlStatus, fetchAlertControl, sendAlertAction, subscribeToAlertControl } from "../shared/alert-control.ts";
import { type AlertType, subTiers, tierLabel } from "../shared/alerts.ts";
import { t } from "../shared/i18n.ts";
import { isRecord } from "../shared/json.ts";
import { postPreviewMessage, previewAlertMessage } from "../shared/preview-messages.ts";
import { button, getElement } from "./elements.ts";
import type { MediaLibrary } from "./media-library.ts";
import { createOverlayEditor, type OverlayEditor } from "./overlay-editor.ts";

// Alertbox editor
export async function setupAlertboxEditor(media: MediaLibrary): Promise<OverlayEditor> {
  const amount = document.createElement("input");
  amount.type = "number";
  amount.min = "0";
  amount.className = "number";
  const from = document.createElement("input");
  from.placeholder = t("test.twitch_name");
  from.autocomplete = "off";
  from.spellcheck = false;
  from.title = t("test.twitch_name.hint");
  const tier = document.createElement("select");
  tier.setAttribute("aria-label", t("test.tier"));
  tier.append(...subTiers.map((value) => new Option(tierLabel(value), value)));
  tier.value = "1";
  const message = document.createElement("input");
  message.placeholder = t("test.message");
  message.autocomplete = "off";
  message.setAttribute("aria-label", t("test.message.label"));
  let type: AlertType = "follow";

  const selectType = (section: string): void => {
    type = alertTypeForSection(section);
    const definition = alertTypeDefinitions[type];
    const { counted } = definition;
    amount.disabled = counted === null;
    amount.value = "";
    amount.placeholder = counted === null ? "" : String(defaultTestAmount(type));
    amount.title = counted === null ? "" : t(counted.amount);
    amount.setAttribute("aria-label", amount.title || t("test.number"));
    tier.hidden = !definition.tiers;
    message.hidden = !definition.message;
    sendTest.title = t(definition.test);
  };

  const testAlert = (): Readonly<Record<string, unknown>> => ({
    type,
    ...(amount.disabled ? {} : { amount: Number(amount.value || amount.placeholder) }),
    ...(from.value.trim() === "" ? {} : { userName: from.value.trim() }),
    ...(tier.hidden ? {} : { tier: tier.value }),
    ...(message.hidden || message.value.trim() === "" ? {} : { message: message.value.trim() }),
  });

  const showInPreview = button(t("test.preview"), "secondary", () => {
    const alert = testAlert();
    void lookUpUser(from.value.trim()).then((user) => postPreviewMessage(editor.frame, previewAlertMessage, { alert: { ...alert, ...user } }));
  });
  const sendTest = button(t("test.send"), "secondary", () => {
    fetch("/api/alerts/test", {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(testAlert()),
    }).then(
      (response) =>
        response.ok ? editor.showStatus("ok", t("test.sent")) : editor.showStatus("error", t("test.failed", { error: `HTTP ${response.status}` })),
      (error: unknown) => editor.showStatus("error", t("test.failed", { error: error instanceof Error ? error.message : String(error) })),
    );
  });

  const editor = await createOverlayEditor({
    container: getElement("alertbox-editor", HTMLElement),
    title: "overlay.alertbox",
    overlayId: alertboxOverlayId,
    schema: alertboxSettings,
    previewPath: "/alertbox/?preview",
    overlayPath: "/alertbox/",
    overlayHint: "alertbox.url_hint",
    media,
    onSectionChange: selectType,
  });
  selectType(editor.activeSection() ?? "");

  const testRow = document.createElement("div");
  testRow.className = "alert-test";
  const label = document.createElement("span");
  label.className = "muted";
  label.textContent = t("test.label");
  testRow.append(label, amount, tier, from, message, showInPreview, sendTest);
  editor.toolbar.parentElement?.append(testRow, setupAlertControl());
  return editor;
}

function defaultTestAmount(type: AlertType): number {
  return type === "cheer" ? 100 : 5;
}

async function lookUpUser(name: string): Promise<Readonly<Record<string, unknown>>> {
  if (name === "") {
    return {};
  }
  try {
    const response = await fetch(`/api/twitch/logins/${encodeURIComponent(name.replace(/^@/, ""))}`, { cache: "no-store" });
    const data: unknown = response.ok ? await response.json() : null;
    if (isRecord(data)) {
      return { userName: data["displayName"], userLogin: data["login"], avatarUrl: data["largeProfileImageUrl"] };
    }
  } catch {
    return { userLogin: name.toLowerCase() };
  }
  return { userLogin: name.toLowerCase() };
}

// Alert control
function setupAlertControl(): HTMLElement {
  const banner = getElement("pause-banner", HTMLDivElement);
  const row = document.createElement("div");
  row.className = "alert-test alert-control";
  const label = document.createElement("span");
  label.className = "muted";
  label.textContent = t("control.live");
  const status = document.createElement("p");
  status.className = "hint";
  status.setAttribute("role", "status");
  const run = (action: AlertAction): void => {
    status.textContent = "";
    sendAlertAction(action).then(render, (error: unknown) => (status.textContent = error instanceof Error ? error.message : String(error)));
  };
  const replay = button(t("control.replay"), "secondary", () => run("replay"));
  replay.title = t("control.replay.hint");
  const skip = button(t("control.skip"), "secondary", () => run("skip"));
  skip.title = t("control.skip.hint");
  let paused = false;
  const pause = button(t("control.pause"), "secondary", () => run(paused ? "resume" : "pause"));
  pause.title = t("control.pause.hint");
  const render = (control: AlertControlStatus): void => {
    paused = control.paused;
    banner.hidden = !paused;
    pause.textContent = t(paused ? "control.resume" : "control.pause");
    pause.classList.toggle("active", paused);
  };
  getElement("resume-alerts", HTMLButtonElement).addEventListener("click", () => run("resume"));
  subscribeToAlertControl(render);
  void fetchAlertControl().then(render);
  row.append(label, replay, skip, pause, status);
  return row;
}
