import { getLocalJson, putJson } from "../shared/http.ts";
import { t } from "../shared/i18n.ts";
import { isRecord } from "../shared/json.ts";
import { getElement } from "./elements.ts";

// Types
export type UpdateStatus = {
  readonly isEnabled: boolean;
  readonly release: { readonly version: string; readonly url: string } | null;
};

// Parsing
export function parseUpdateStatus(data: unknown): UpdateStatus | null {
  if (!isRecord(data) || typeof data["enabled"] !== "boolean") {
    return null;
  }
  const version = data["version"];
  const url = data["url"];
  const release = data["available"] === true && typeof version === "string" && typeof url === "string" ? { version, url } : null;
  return { isEnabled: data["enabled"], release };
}

// Requests
async function fetchStatus(): Promise<UpdateStatus | null> {
  try {
    return parseUpdateStatus(await getLocalJson("/api/update"));
  } catch {
    return null;
  }
}

async function saveSetting(isEnabled: boolean): Promise<UpdateStatus | null> {
  const response = await putJson("/api/update", { checkForUpdates: isEnabled });
  return parseUpdateStatus(await response.json());
}

// Settings page
export async function setupUpdateCheck(): Promise<void> {
  const link = getElement("update-link", HTMLAnchorElement);
  const field = getElement("update-check-field", HTMLDivElement);
  const checkbox = getElement("update-check", HTMLInputElement);
  const show = (status: UpdateStatus): void => {
    checkbox.checked = status.isEnabled;
    field.hidden = false;
    link.hidden = status.release === null;
    if (status.release !== null) {
      link.href = status.release.url;
      link.textContent = t("page.update", { version: status.release.version });
    }
  };
  const status = await fetchStatus();
  if (status === null) {
    return;
  }
  show(status);
  checkbox.addEventListener("change", () => {
    checkbox.disabled = true;
    saveSetting(checkbox.checked)
      .then(
        (saved) => {
          if (saved !== null) {
            show(saved);
          }
        },
        () => {
          checkbox.checked = !checkbox.checked;
        },
      )
      .finally(() => {
        checkbox.disabled = false;
      });
  });
}
