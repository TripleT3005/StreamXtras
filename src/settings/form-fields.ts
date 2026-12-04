import { t } from "../shared/i18n.ts";
import type { BooleanSetting, ChoiceSetting, ColorSetting, FontSetting, MultiChoiceSetting, NumberSetting, Setting, TextSetting } from "../shared/settings.ts";

// Types
interface LocalFontData {
  readonly family: string;
}

type WindowWithLocalFonts = Window & { queryLocalFonts?: () => Promise<readonly LocalFontData[]> };

export interface Field {
  readonly element: HTMLElement;
  read(): unknown;
  write(value: unknown): void;
}

// Fields
export function createTextField(id: string, setting: TextSetting): Field {
  const { wrapper, control } = createLabeledField(id, setting);
  const input = document.createElement("input");
  input.id = id;
  input.placeholder = t(setting.placeholder);
  input.autocomplete = "off";
  input.spellcheck = false;
  if (setting.suggestions.length > 0 || setting.suggestionsUrl !== undefined) {
    const list = document.createElement("datalist");
    list.id = `${id}-suggestions`;
    list.append(...setting.suggestions.map((suggestion) => new Option(suggestion)));
    input.setAttribute("list", list.id);
    control.append(list);
    if (setting.suggestionsUrl !== undefined) {
      void loadSuggestions(setting.suggestionsUrl).then((suggestions) => list.append(...suggestions.map((suggestion) => new Option(suggestion))));
    }
  }
  control.prepend(input);
  return {
    element: wrapper,
    read: () => input.value.trim(),
    write: (value) => (input.value = typeof value === "string" ? value : ""),
  };
}

async function loadSuggestions(url: string): Promise<readonly string[]> {
  try {
    const response = await fetch(url, { cache: "no-store" });
    const data: unknown = response.ok ? await response.json() : [];
    return Array.isArray(data) ? data.filter((item): item is string => typeof item === "string") : [];
  } catch {
    return [];
  }
}

export function createFontField(id: string, setting: FontSetting): Field {
  const { wrapper, control } = createLabeledField(id, setting);
  const customValue = "__custom__";
  const select = document.createElement("select");
  select.id = id;
  const custom = document.createElement("input");
  custom.placeholder = t("form.font.name");
  custom.autocomplete = "off";
  custom.spellcheck = false;
  custom.setAttribute("aria-label", t("form.font.name"));
  custom.hidden = true;

  let fonts: readonly string[] = setting.suggestions;
  const renderOptions = (selected: string): void => {
    const options = [new Option(t("form.font.system"), ""), ...fonts.map((font) => fontOption(font)), new Option(t("form.font.other"), customValue)];
    select.replaceChildren(...options);
    const isListed = selected === "" || fonts.includes(selected);
    select.value = isListed ? selected : customValue;
    custom.hidden = isListed;
    custom.value = isListed ? "" : selected;
  };
  const read = (): string => (select.value === customValue ? custom.value.trim() : select.value);

  select.addEventListener("change", () => {
    custom.hidden = select.value !== customValue;
    if (!custom.hidden) {
      custom.focus();
    }
  });
  control.append(select);

  const queryLocalFonts = (window as WindowWithLocalFonts).queryLocalFonts;
  if (queryLocalFonts !== undefined) {
    const load = document.createElement("button");
    load.type = "button";
    load.className = "secondary";
    load.textContent = t("form.font.installed");
    load.title = t("form.font.installed.hint");
    load.addEventListener("click", () => {
      queryLocalFonts.call(window).then(
        (installed) => {
          fonts = [...new Set(installed.map((font) => font.family))].sort((first, second) => first.localeCompare(second));
          renderOptions(read());
          load.remove();
        },
        () => (load.textContent = t("form.font.not_allowed")),
      );
    });
    control.append(load);
  }
  wrapper.insertBefore(custom, control.nextSibling);
  renderOptions(setting.default);

  return {
    element: wrapper,
    read,
    write: (value) => renderOptions(typeof value === "string" ? value : setting.default),
  };
}

function fontOption(font: string): HTMLOptionElement {
  const option = new Option(font, font);
  option.style.fontFamily = `"${font.replace(/["\\]/g, "")}", system-ui`;
  return option;
}

export function createNumberField(id: string, setting: NumberSetting): Field {
  const { wrapper, control } = createLabeledField(id, setting);
  const range = document.createElement("input");
  const number = document.createElement("input");
  for (const input of [range, number]) {
    input.min = String(setting.min);
    input.max = String(setting.max);
    input.step = String(setting.step);
  }
  range.type = "range";
  range.setAttribute("aria-label", t(setting.label));
  range.tabIndex = -1;
  number.type = "number";
  number.id = id;
  number.className = "number";
  range.addEventListener("input", () => (number.value = range.value));
  number.addEventListener("input", () => (range.value = number.value));
  control.append(range, number);
  if (setting.unit !== "") {
    const unit = document.createElement("span");
    unit.className = "unit";
    unit.textContent = t(setting.unit);
    control.append(unit);
  }
  return {
    element: wrapper,
    read: () => clamp(Math.round(Number(number.value)), setting.min, setting.max, setting.default),
    write: (value) => {
      const text = String(typeof value === "number" ? value : setting.default);
      number.value = text;
      range.value = text;
    },
  };
}

export function createBooleanField(id: string, setting: BooleanSetting): Field {
  const wrapper = document.createElement("div");
  wrapper.className = "field checkbox";
  const input = document.createElement("input");
  input.type = "checkbox";
  input.id = id;
  const label = document.createElement("label");
  label.htmlFor = id;
  label.textContent = t(setting.label);
  wrapper.append(input, label);
  appendHint(wrapper, setting.hint);
  return {
    element: wrapper,
    read: () => input.checked,
    write: (value) => (input.checked = value === true),
  };
}

export function createChoiceField(id: string, setting: ChoiceSetting): Field {
  const { wrapper, control } = createLabeledField(id, setting);
  const select = document.createElement("select");
  select.id = id;
  select.append(...setting.options.map((option) => new Option(t(option.label), option.value)));
  control.append(select);
  return {
    element: wrapper,
    read: () => select.value,
    write: (value) => (select.value = typeof value === "string" ? value : setting.default),
  };
}

export function createMultiChoiceField(id: string, setting: MultiChoiceSetting): Field {
  const wrapper = document.createElement("fieldset");
  wrapper.className = "field choices";
  const legend = document.createElement("legend");
  legend.textContent = t(setting.label);
  wrapper.append(legend);
  const inputs = setting.options.map((option) => {
    const input = document.createElement("input");
    input.type = "checkbox";
    input.id = `${id}-${option.value}`;
    input.value = option.value;
    const label = document.createElement("label");
    label.htmlFor = input.id;
    label.textContent = t(option.label);
    const item = document.createElement("span");
    item.className = "choice";
    item.append(input, label);
    wrapper.append(item);
    return input;
  });
  appendHint(wrapper, setting.hint);
  return {
    element: wrapper,
    read: () => inputs.filter((input) => input.checked).map((input) => input.value),
    write: (value) => {
      const selected = Array.isArray(value) ? value : [];
      for (const input of inputs) {
        input.checked = selected.includes(input.value);
      }
    },
  };
}

export function createColorField(id: string, setting: ColorSetting): Field {
  const { wrapper, control } = createLabeledField(id, setting);
  const color = document.createElement("input");
  color.type = "color";
  color.id = id;
  const opacity = document.createElement("input");
  opacity.type = "range";
  opacity.min = "0";
  opacity.max = "100";
  opacity.setAttribute("aria-label", t("form.color.opacity", { setting: t(setting.label) }));
  const output = document.createElement("span");
  output.className = "unit";
  const updateOutput = (): void => {
    output.textContent = `${opacity.value}%`;
  };
  opacity.addEventListener("input", updateOutput);
  control.append(color, opacity, output);
  return {
    element: wrapper,
    read: () =>
      `${color.value}${Math.round((Number(opacity.value) / 100) * 255)
        .toString(16)
        .padStart(2, "0")}`,
    write: (value) => {
      const text = typeof value === "string" && /^#[0-9a-f]{6}([0-9a-f]{2})?$/i.test(value) ? value : setting.default;
      color.value = text.slice(0, 7);
      opacity.value = String(text.length === 9 ? Math.round((parseInt(text.slice(7), 16) / 255) * 100) : 100);
      updateOutput();
    },
  };
}
// Helpers
export function createLabeledField(id: string, setting: Setting): { wrapper: HTMLDivElement; control: HTMLDivElement } {
  const wrapper = document.createElement("div");
  wrapper.className = "field";
  const label = document.createElement("label");
  label.htmlFor = id;
  label.textContent = t(setting.label);
  const control = document.createElement("div");
  control.className = "control";
  wrapper.append(label, control);
  appendHint(wrapper, setting.hint);
  return { wrapper, control };
}

export function appendHint(wrapper: HTMLElement, hint: string | undefined): void {
  if (hint !== undefined) {
    const paragraph = document.createElement("p");
    paragraph.className = "hint";
    paragraph.textContent = t(hint);
    wrapper.append(paragraph);
  }
}

function clamp(value: number, min: number, max: number, fallback: number): number {
  return Number.isFinite(value) ? Math.min(max, Math.max(min, value)) : fallback;
}
