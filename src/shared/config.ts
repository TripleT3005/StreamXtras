import { subscribeToCompanionState } from "./companion-events.ts";
import { getLocalJson, putJson } from "./http.ts";
import { isRecord } from "./json.ts";

// Types
export type ConfigSource = Readonly<Record<string, unknown>>;

// Loading
export async function loadOverlaySettings(overlayId: string, search: string): Promise<ConfigSource> {
  const storedValues = await fetchOverlaySettings(overlayId);
  const urlValues = Object.fromEntries(new URLSearchParams(search));
  return { ...storedValues, ...urlValues };
}

export async function fetchOverlaySettings(overlayId: string): Promise<ConfigSource> {
  return (await requestOverlaySettings(overlayId)) ?? {};
}

export async function saveOverlaySettings(overlayId: string, settings: ConfigSource): Promise<void> {
  await putJson(settingsUrl(overlayId), settings);
}

export function subscribeToSettings(overlayId: string, listener: (settings: ConfigSource) => void): () => void {
  const read = (data: unknown): ConfigSource | null =>
    isRecord(data) && data["overlay"] === overlayId && isRecord(data["settings"]) ? data["settings"] : null;
  return subscribeToCompanionState("settings", read, () => requestOverlaySettings(overlayId), listener);
}

async function requestOverlaySettings(overlayId: string): Promise<ConfigSource | null> {
  try {
    const data = await getLocalJson(settingsUrl(overlayId));
    return isRecord(data) ? data : null;
  } catch (error: unknown) {
    console.error(`Loading the settings of ${overlayId} failed`, error);
    return null;
  }
}

function settingsUrl(overlayId: string): string {
  return `/api/overlays/${encodeURIComponent(overlayId)}/settings`;
}

// Readers
export function readString(source: ConfigSource, key: string, fallback: string): string {
  const value = source[key];
  return typeof value === "string" ? value.trim() : fallback;
}

export function readInteger(source: ConfigSource, key: string, fallback: number, min: number, max: number): number {
  const value = source[key];
  const parsed = typeof value === "string" && value.trim() !== "" ? Number(value) : value;
  if (typeof parsed !== "number" || !Number.isInteger(parsed)) {
    return fallback;
  }
  return Math.min(max, Math.max(min, parsed));
}

export function readBoolean(source: ConfigSource, key: string, fallback: boolean): boolean {
  const value = source[key];
  if (typeof value === "boolean") {
    return value;
  }
  if (value === "true" || value === "1") {
    return true;
  }
  if (value === "false" || value === "0") {
    return false;
  }
  return fallback;
}

export function readColor(source: ConfigSource, key: string, fallback: string): string {
  const value = source[key];
  return typeof value === "string" && /^#[0-9a-f]{6}([0-9a-f]{2})?$/i.test(value.trim()) ? value.trim().toLowerCase() : fallback;
}

export function readMediaReference(source: ConfigSource, key: string, fallback: string): string {
  const value = source[key];
  if (typeof value !== "string") {
    return fallback;
  }
  return value === "" || isMediaReference(value) ? value : fallback;
}

export function isMediaReference(value: string): boolean {
  return /^assets\/(sounds|images)\/[a-z0-9-]+\.(wav|svg)$/.test(value) || /^media\/[a-z0-9-]+\.(mp3|ogg|wav|png|gif|webp|jpg|mp4|webm)$/.test(value);
}

export function mediaUrl(reference: string): string | null {
  return isMediaReference(reference) ? `/${reference}` : null;
}

export function isVideoReference(reference: string): boolean {
  return isMediaReference(reference) && /\.(mp4|webm)$/.test(reference);
}

export function readStringList(source: ConfigSource, key: string, fallback: readonly string[]): readonly string[] {
  const value = source[key];
  const items = typeof value === "string" ? value.split(",") : Array.isArray(value) ? value : null;
  if (items === null) {
    return fallback;
  }
  return items
    .filter((item): item is string => typeof item === "string")
    .map((item) => item.trim())
    .filter((item) => item !== "");
}
