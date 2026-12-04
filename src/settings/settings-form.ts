import { t } from "../shared/i18n.ts";
import type { BooleanSetting, ListSetting, Setting, SettingsSchema } from "../shared/settings.ts";
import { defaultSettings } from "../shared/settings.ts";
import { button } from "./elements.ts";
import {
  appendHint,
  createBooleanField,
  createChoiceField,
  createColorField,
  createFontField,
  createMultiChoiceField,
  createNumberField,
  createTextField,
  type Field,
} from "./form-fields.ts";
import { createMediaField } from "./media-field.ts";
import type { MediaLibrary } from "./media-library.ts";

// Types
export type FormValues = Readonly<Record<string, unknown>>;

export interface SettingsForm {
  readonly element: HTMLElement;
  values(): FormValues;
  setValues(values: FormValues): void;
  activeSection(): string | null;
}

interface SectionView {
  readonly tab: HTMLElement;
  readonly button: HTMLButtonElement;
  readonly panel: HTMLElement;
}

// Form
export interface FormContext {
  readonly media: MediaLibrary;
  readonly onSectionChange?: ((section: string) => void) | undefined;
}

export function createSettingsForm(schema: SettingsSchema, idPrefix: string, onChange: () => void, context: FormContext): SettingsForm {
  const element = document.createElement("div");
  element.className = "settings-form";
  const groups = new Map<string, HTMLFieldSetElement>();
  const fields = new Map<string, Field>();
  const sections = new Map<string, SectionView>();
  const sectionNav = document.createElement("div");
  sectionNav.className = "section-nav";
  sectionNav.setAttribute("role", "tablist");
  sectionNav.setAttribute("aria-orientation", "vertical");
  const sectionPanels = document.createElement("div");
  sectionPanels.className = "section-panels";
  let active: string | null = null;

  const selectSection = (name: string): void => {
    active = name;
    for (const [sectionName, view] of sections) {
      const isActive = sectionName === name;
      view.button.setAttribute("aria-selected", String(isActive));
      view.button.tabIndex = isActive ? 0 : -1;
      view.panel.hidden = !isActive;
    }
    context.onSectionChange?.(name);
  };

  const sectionFor = (name: string): SectionView => {
    const existing = sections.get(name);
    if (existing !== undefined) {
      return existing;
    }
    const id = `${idPrefix}-section-${sections.size}`;
    const tab = document.createElement("div");
    tab.className = "section-tab";
    const sectionButton = button(t(name), "", () => selectSection(name));
    sectionButton.id = `${id}-tab`;
    sectionButton.setAttribute("role", "tab");
    sectionButton.setAttribute("aria-controls", `${id}-panel`);
    sectionButton.addEventListener("keydown", (event) =>
      moveSectionFocus(
        event,
        [...sections.values()].map((view) => view.button),
      ),
    );
    tab.append(sectionButton);
    const panel = document.createElement("div");
    panel.id = `${id}-panel`;
    panel.setAttribute("role", "tabpanel");
    panel.setAttribute("aria-labelledby", sectionButton.id);
    const view = { tab, button: sectionButton, panel };
    sections.set(name, view);
    sectionNav.append(tab);
    sectionPanels.append(panel);
    if (sections.size === 1) {
      element.classList.add("sectioned");
      element.append(sectionNav, sectionPanels);
    }
    return view;
  };

  for (const [key, setting] of Object.entries(schema)) {
    const id = `${idPrefix}-${key}`;
    const section = setting.section === undefined ? null : sectionFor(setting.section);
    const isToggle = section !== null && setting.kind === "boolean" && setting.sectionToggle;
    const field = isToggle ? createSectionToggle(id, setting) : createField(id, setting, context);
    field.element.addEventListener("input", onChange);
    field.element.addEventListener("change", onChange);
    fields.set(key, field);
    if (isToggle) {
      section.tab.prepend(field.element);
      continue;
    }
    const groupKey = `${setting.section ?? ""}/${setting.group}`;
    let group = groups.get(groupKey);
    if (group === undefined) {
      group = document.createElement("fieldset");
      group.className = "settings-group";
      if (setting.group !== "") {
        const legend = document.createElement("legend");
        legend.textContent = t(setting.group);
        group.append(legend);
      }
      groups.set(groupKey, group);
      (section?.panel ?? element).append(group);
    }
    group.append(field.element);
  }

  const first = sections.keys().next();
  if (first.done !== true) {
    selectSection(first.value);
  }

  return {
    element,
    values: () => Object.fromEntries([...fields].map(([key, field]) => [key, field.read()])),
    setValues: (values) => {
      for (const [key, field] of fields) {
        field.write(values[key]);
      }
    },
    activeSection: () => active,
  };
}

function moveSectionFocus(event: KeyboardEvent, buttons: readonly HTMLButtonElement[]): void {
  if (event.key !== "ArrowDown" && event.key !== "ArrowUp") {
    return;
  }
  event.preventDefault();
  const index = event.currentTarget instanceof HTMLButtonElement ? buttons.indexOf(event.currentTarget) : -1;
  const next = buttons[(index + (event.key === "ArrowDown" ? 1 : buttons.length - 1)) % buttons.length];
  next?.focus();
  next?.click();
}

function createSectionToggle(id: string, setting: BooleanSetting): Field {
  const input = document.createElement("input");
  input.type = "checkbox";
  input.id = id;
  input.setAttribute("aria-label", t(setting.label));
  input.title = t("form.section_toggle");
  return {
    element: input,
    read: () => input.checked,
    write: (value) => (input.checked = value === true),
  };
}

function createField(id: string, setting: Setting, context: FormContext): Field {
  switch (setting.kind) {
    case "list":
      return createListField(id, setting, context);
    case "text":
      return createTextField(id, setting);
    case "font":
      return createFontField(id, setting);
    case "number":
      return createNumberField(id, setting);
    case "boolean":
      return createBooleanField(id, setting);
    case "choice":
      return createChoiceField(id, setting);
    case "multi-choice":
      return createMultiChoiceField(id, setting);
    case "color":
      return createColorField(id, setting);
    case "media":
      return createMediaField(id, setting, context.media);
  }
}

// Fields
function createListField(id: string, setting: ListSetting, context: FormContext): Field {
  interface Entry {
    readonly element: HTMLElement;
    readonly form: SettingsForm;
    readonly title: HTMLElement;
    readonly up: HTMLButtonElement;
    readonly down: HTMLButtonElement;
  }

  const wrapper = document.createElement("div");
  wrapper.className = "field list";
  appendHint(wrapper, setting.hint);
  const items = document.createElement("div");
  items.className = "list-items";
  let entries: Entry[] = [];
  let created = 0;

  const changed = (): void => {
    wrapper.dispatchEvent(new Event("change", { bubbles: true }));
  };

  const render = (): void => {
    entries.forEach((entry, index) => {
      entry.title.textContent = t("form.list.item", { item: t(setting.itemLabel), number: index + 1 });
      entry.up.disabled = index === 0;
      entry.down.disabled = index === entries.length - 1;
    });
    items.replaceChildren(...entries.map((entry) => entry.element));
    add.hidden = entries.length >= setting.maxItems;
  };

  const move = (entry: Entry, offset: number): void => {
    const index = entries.indexOf(entry);
    const target = index + offset;
    if (index < 0 || target < 0 || target >= entries.length) {
      return;
    }
    entries.splice(index, 1);
    entries.splice(target, 0, entry);
    render();
    changed();
  };

  const createEntry = (values: FormValues): Entry => {
    created += 1;
    const element = document.createElement("div");
    element.className = "list-item";
    const header = document.createElement("div");
    header.className = "list-item-header";
    const title = document.createElement("span");
    title.className = "list-item-title";
    const form = createSettingsForm(setting.itemSchema, `${id}-${created}`, () => undefined, context);
    form.setValues(values);
    const up = button("\u2191", "secondary icon", () => move(entry, -1));
    up.setAttribute("aria-label", t("form.list.up"));
    up.title = t("form.list.up");
    const down = button("\u2193", "secondary icon", () => move(entry, 1));
    down.setAttribute("aria-label", t("form.list.down"));
    down.title = t("form.list.down");
    const remove = button(t("form.list.remove"), "secondary", () => {
      entries = entries.filter((candidate) => candidate !== entry);
      render();
      changed();
    });
    const entry: Entry = { element, form, title, up, down };
    header.append(title, up, down, remove);
    element.append(header, form.element);
    return entry;
  };

  const add = button(t(setting.addLabel), "secondary", () => {
    entries.push(createEntry(defaultSettings(setting.itemSchema)));
    render();
    changed();
    entries.at(-1)?.element.querySelector<HTMLElement>("select, input")?.focus();
  });
  wrapper.append(items, add);

  return {
    element: wrapper,
    read: () => entries.map((entry) => entry.form.values()),
    write: (value) => {
      entries = (Array.isArray(value) ? value : []).filter((item): item is FormValues => typeof item === "object" && item !== null).map(createEntry);
      render();
    },
  };
}
