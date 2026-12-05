import { chatboxOverlayId, chatboxSettings } from "../overlays/chatbox/chatbox-config.ts";
import { goalKindForSection, goalOverlayId, goalSettings } from "../overlays/goal/goal-config.ts";
import { recentOverlayId, recentSettings, recentTypeForSection } from "../overlays/recent/recent-config.ts";
import { topEmotesOverlayId, topEmotesSettings } from "../overlays/topemotes/topemotes-config.ts";
import { t } from "../shared/i18n.ts";
import { generalSection, type SettingsSchema, type TextSetting } from "../shared/settings.ts";
import { normalizeChannel } from "../shared/twitch/twitch-chat-source.ts";
import { setupAlertboxEditor } from "./alertbox-editor.ts";
import { getElement } from "./elements.ts";
import type { MediaLibrary } from "./media-library.ts";
import { createOverlayEditor, type OverlayEditor, type OverlayEditorOptions } from "./overlay-editor.ts";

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
    ...channelOptions(),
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
  return createSectionPreviewEditor(
    {
      container: getElement("goals-editor", HTMLElement),
      title: "overlay.goals",
      overlayId: goalOverlayId,
      schema: goalSettings,
      previewPath: "/goal/?preview&goal=followers",
      overlayPath: "/goal/?goal=followers",
      overlayHint: "goal.url_hint",
      media,
    },
    (section) => `/goal/?preview&goal=${goalKindForSection(section)}`,
  );
}

async function setupRecentEditor(media: MediaLibrary): Promise<OverlayEditor> {
  return createSectionPreviewEditor(
    {
      container: getElement("recent-editor", HTMLElement),
      title: "overlay.recent",
      overlayId: recentOverlayId,
      schema: recentSettings,
      previewPath: "/recent/?preview&type=follow",
      overlayPath: "/recent/?type=follow",
      overlayHint: "recent.url_hint",
      media,
    },
    (section) => `/recent/?preview&type=${recentTypeForSection(section)}`,
  );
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
    ...channelOptions(),
  });
  return editor;
}

// Helpers
function channelOptions<S extends SettingsSchema & { readonly channel: TextSetting }>(): Pick<OverlayEditorOptions<S>, "keepOnReset" | "prepareSave"> {
  return {
    keepOnReset: ["channel"],
    prepareSave: (values) => {
      const channel = normalizeChannel(values.channel);
      return channel === null ? "editor.invalid_channel" : { ...values, channel };
    },
  };
}

// The preview follows the selected section, except for the general section that every type shares.
async function createSectionPreviewEditor<S extends SettingsSchema>(
  options: OverlayEditorOptions<S>,
  previewPathFor: (section: string) => string,
): Promise<OverlayEditor> {
  let editor: OverlayEditor | null = null;
  let previewPath = options.previewPath;
  editor = await createOverlayEditor({
    ...options,
    onSectionChange: (section) => {
      const path = previewPathFor(section);
      if (path !== previewPath && section !== generalSection) {
        previewPath = path;
        editor?.setPreviewPath(path);
      }
    },
  });
  return editor;
}
