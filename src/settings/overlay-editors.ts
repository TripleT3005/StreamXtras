import { chatboxOverlayId, chatboxSettings } from "../overlays/chatbox/chatbox-config.ts";
import { goalKindForSection, goalOverlayId, goalSettings } from "../overlays/goal/goal-config.ts";
import { recentOverlayId, recentSettings, recentTypeForSection } from "../overlays/recent/recent-config.ts";
import { topEmotesOverlayId, topEmotesSettings } from "../overlays/topemotes/topemotes-config.ts";
import { t } from "../shared/i18n.ts";
import { generalSection } from "../shared/settings.ts";
import { normalizeChannel } from "../shared/twitch/twitch-chat-source.ts";
import { setupAlertboxEditor } from "./alertbox-editor.ts";
import { getElement } from "./elements.ts";
import type { MediaLibrary } from "./media-library.ts";
import { createOverlayEditor, type OverlayEditor } from "./overlay-editor.ts";

// Editors
export async function setupOverlayEditors(media: MediaLibrary, editors: Map<string, OverlayEditor>): Promise<void> {
  const register =
    (name: string) =>
    (editor: OverlayEditor): void => {
      editors.set(name, editor);
    };
  await Promise.all([
    setupChatboxEditor(media).then(register("chatbox")),
    setupAlertboxEditor(media).then(register("alertbox")),
    setupGoalsEditor(media).then(register("goals")),
    setupRecentEditor(media).then(register("recent")),
    setupTopEmotesEditor(media).then(register("topemotes")),
  ]);
}

async function setupChatboxEditor(media: MediaLibrary): Promise<OverlayEditor> {
  const editor = await createOverlayEditor({
    container: getElement("chatbox-editor", HTMLElement),
    title: "overlay.chatbox",
    overlayId: chatboxOverlayId,
    schema: chatboxSettings,
    previewPath: "/chatbox/?preview",
    overlayPath: "/chatbox/",
    media,
    keepOnReset: ["channel"],
    prepareSave: (values) => {
      const channel = normalizeChannel(values.channel);
      return channel === null ? "editor.invalid_channel" : { ...values, channel };
    },
  });

  const toggle = document.createElement("label");
  toggle.className = "toggle";
  toggle.title = t("chatbox.live_preview.hint");
  const live = document.createElement("input");
  live.type = "checkbox";
  live.addEventListener("change", () => editor.setPreviewPath(live.checked ? "/chatbox/?preview=live" : "/chatbox/?preview"));
  toggle.append(live, ` ${t("chatbox.live_preview")}`);
  editor.toolbar.append(toggle);
  return editor;
}

async function setupGoalsEditor(media: MediaLibrary): Promise<OverlayEditor> {
  let editor: OverlayEditor | null = null;
  let previewPath = "/goal/?preview&goal=followers";
  const editorPromise = createOverlayEditor({
    container: getElement("goals-editor", HTMLElement),
    title: "overlay.goals",
    overlayId: goalOverlayId,
    schema: goalSettings,
    previewPath,
    overlayPath: "/goal/?goal=followers",
    overlayHint: "goal.url_hint",
    media,
    onSectionChange: (section) => {
      const path = `/goal/?preview&goal=${goalKindForSection(section)}`;
      if (path !== previewPath && section !== generalSection) {
        previewPath = path;
        editor?.setPreviewPath(path);
      }
    },
  });
  editor = await editorPromise;
  return editor;
}

async function setupRecentEditor(media: MediaLibrary): Promise<OverlayEditor> {
  let editor: OverlayEditor | null = null;
  let previewPath = "/recent/?preview&type=follow";
  const editorPromise = createOverlayEditor({
    container: getElement("recent-editor", HTMLElement),
    title: "overlay.recent",
    overlayId: recentOverlayId,
    schema: recentSettings,
    previewPath,
    overlayPath: "/recent/?type=follow",
    overlayHint: "recent.url_hint",
    media,
    onSectionChange: (section) => {
      const path = `/recent/?preview&type=${recentTypeForSection(section)}`;
      if (path !== previewPath && section !== generalSection) {
        previewPath = path;
        editor?.setPreviewPath(path);
      }
    },
  });
  editor = await editorPromise;
  return editor;
}

async function setupTopEmotesEditor(media: MediaLibrary): Promise<OverlayEditor> {
  const editor = await createOverlayEditor({
    container: getElement("topemotes-editor", HTMLElement),
    title: "overlay.topemotes",
    overlayId: topEmotesOverlayId,
    schema: topEmotesSettings,
    previewPath: "/topemotes/?preview",
    overlayPath: "/topemotes/",
    overlayHint: "topemotes.url_hint",
    media,
    keepOnReset: ["channel"],
    prepareSave: (values) => {
      const channel = normalizeChannel(values.channel);
      return channel === null ? "editor.invalid_channel" : { ...values, channel };
    },
  });
  return editor;
}
