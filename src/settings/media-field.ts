import { isVideoReference, mediaUrl } from "../shared/config.ts";
import { t } from "../shared/i18n.ts";
import type { MediaKind, MediaSetting } from "../shared/settings.ts";
import { button } from "./elements.ts";
import { createLabeledField, type Field } from "./form-fields.ts";
import { MAX_UPLOAD_BYTES, type MediaLibrary, UnsupportedFormatError, UploadTooLargeError } from "./media-library.ts";

// Media field
export function createMediaField(id: string, setting: MediaSetting, media: MediaLibrary): Field {
  const { wrapper, control } = createLabeledField(id, setting);
  const select = document.createElement("select");
  select.id = id;
  const upload = document.createElement("input");
  upload.type = "file";
  upload.hidden = true;
  upload.accept = setting.accepts.map((kind) => uploadTypes[kind]).join(",");
  const uploadButton = button(t("form.media.upload"), "secondary", () => upload.click());
  uploadButton.title = t("form.media.upload.hint");
  const deleteButton = button(t("form.media.delete"), "secondary", () => void removeCurrent());
  const status = document.createElement("p");
  status.className = "hint";
  const shows = (kind: MediaKind): boolean => setting.accepts.includes(kind);
  const preview = shows("image") ? document.createElement("img") : null;
  if (preview !== null) {
    preview.className = "media-thumbnail";
    preview.alt = "";
  }
  const videoPreview = shows("video") ? document.createElement("video") : null;
  if (videoPreview !== null) {
    videoPreview.className = "media-thumbnail";
    videoPreview.muted = true;
    videoPreview.preload = "metadata";
  }
  const play = shows("sound") ? button(t("form.media.play"), "secondary", () => playCurrent()) : null;

  let current = setting.default;

  const renderOptions = (): void => {
    const included = optionGroup(
      t("form.media.included"),
      setting.builtIns.map((option) => new Option(t(option.label), option.value)),
    );
    const uploaded = media.files.filter((file) => shows(file.kind));
    const own = optionGroup(
      t("form.media.own"),
      uploaded.map((file) => new Option(file.file, file.value)),
    );
    const isKnown = current === "" || setting.builtIns.some((option) => option.value === current) || uploaded.some((file) => file.value === current);
    const missing = isKnown ? [] : [new Option(t("form.media.missing", { file: current }), current)];
    select.replaceChildren(new Option(t("form.media.none"), ""), included, ...(own.children.length > 0 ? [own] : []), ...missing);
    select.value = current;
    updateControls();
  };

  const updateControls = (): void => {
    const url = mediaUrl(current);
    deleteButton.hidden = !current.startsWith("media/");
    const isVideo = isVideoReference(current);
    if (preview !== null) {
      preview.hidden = url === null || isVideo;
      if (url !== null && !isVideo) {
        preview.src = url;
      }
    }
    if (videoPreview !== null) {
      videoPreview.hidden = url === null || !isVideo;
      if (url !== null && isVideo && !videoPreview.src.endsWith(url)) {
        videoPreview.src = url;
      }
    }
    if (play !== null) {
      play.disabled = url === null;
    }
  };

  const changed = (): void => {
    updateControls();
    wrapper.dispatchEvent(new Event("change", { bubbles: true }));
  };

  const playCurrent = (): void => {
    const url = mediaUrl(current);
    if (url !== null) {
      const audio = new Audio(url);
      audio.volume = 0.7;
      void audio.play().catch(() => (status.textContent = t("form.media.play_failed")));
    }
  };

  const removeCurrent = async (): Promise<void> => {
    const file = current.slice("media/".length);
    try {
      await media.remove(file);
      current = setting.default;
      renderOptions();
      changed();
      status.textContent = t("form.media.deleted");
    } catch (error: unknown) {
      status.textContent = t("form.media.delete_failed", { error: error instanceof Error ? error.message : String(error) });
    }
  };

  const knownValues = (): readonly string[] => [
    "",
    current,
    ...setting.builtIns.map((option) => option.value),
    ...media.files.filter((file) => shows(file.kind)).map((file) => file.value),
  ];

  select.addEventListener("change", () => {
    current = knownValues().find((value) => value === select.value) ?? current;
    status.textContent = "";
    updateControls();
  });
  upload.addEventListener("change", () => {
    const file = upload.files?.[0];
    upload.value = "";
    if (file === undefined) {
      return;
    }
    status.textContent = t("form.media.uploading");
    media.upload(file).then(
      (stored) => {
        current = stored.value;
        renderOptions();
        changed();
        status.textContent = t("form.media.uploaded");
      },
      (error: unknown) => (status.textContent = uploadErrorText(error)),
    );
  });
  let wasConnected = false;
  const unsubscribe = media.subscribe(() => {
    if (wasConnected && !wrapper.isConnected) {
      unsubscribe();
      return;
    }
    wasConnected ||= wrapper.isConnected;
    renderOptions();
  });

  control.append(select, uploadButton, ...(play === null ? [] : [play]), deleteButton, upload);
  for (const thumbnail of [videoPreview, preview]) {
    if (thumbnail !== null) {
      wrapper.insertBefore(thumbnail, control.nextSibling);
    }
  }
  wrapper.append(status);
  renderOptions();

  return {
    element: wrapper,
    read: () => current,
    write: (value) => {
      current = typeof value === "string" ? value : setting.default;
      renderOptions();
    },
  };
}

const uploadTypes: Readonly<Record<MediaKind, string>> = {
  sound: ".mp3,.ogg,.wav,audio/mpeg,audio/ogg,audio/wav",
  image: ".png,.gif,.webp,.jpg,.jpeg,image/png,image/gif,image/webp,image/jpeg",
  video: ".mp4,.webm,video/mp4,video/webm",
};

function uploadErrorText(error: unknown): string {
  if (error instanceof UploadTooLargeError) {
    return t("form.media.too_large", { limit: MAX_UPLOAD_BYTES / (1024 * 1024) });
  }
  if (error instanceof UnsupportedFormatError) {
    return t("form.media.unsupported", { formats: error.formats.join(", ") });
  }
  return t("form.media.upload_failed", { error: error instanceof Error ? error.message : String(error) });
}

function optionGroup(label: string, options: readonly HTMLOptionElement[]): HTMLOptGroupElement {
  const group = document.createElement("optgroup");
  group.label = label;
  group.append(...options);
  return group;
}
