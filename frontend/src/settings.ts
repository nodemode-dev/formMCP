import { DEFAULT_ACCENT, DEFAULT_THEME, THEMES, readChoice, setAccent, setTheme } from "./family-themes";

const OTHERS: [string, string][] = [["profiles", "profiles-toggle"], ["safety", "safety-toggle"], ["demos", "demos-toggle"]];

function find<T extends HTMLElement>(id: string): T | null {
  return document.getElementById(id) as T | null;
}

export function mountSettings(say: (text: string) => void): void {
  const toggle = find<HTMLButtonElement>("settings-toggle");
  const box = find<HTMLElement>("settings");
  const themePick = find<HTMLSelectElement>("theme-pick");
  const accentPick = find<HTMLInputElement>("accent-pick");
  const accentReset = find<HTMLButtonElement>("accent-reset");
  if (!toggle || !box || !themePick || !accentPick || !accentReset) return;

  const choice = readChoice();
  themePick.append(...Object.entries(THEMES).map(([id, theme]) => {
    const option = document.createElement("option");
    option.value = id;
    option.textContent = theme.label;
    return option;
  }));
  themePick.value = THEMES[choice.theme] ? choice.theme : DEFAULT_THEME;
  accentPick.value = /^#[0-9a-f]{6}$/i.test(choice.accentColor) ? choice.accentColor : DEFAULT_ACCENT;
  const accentShown = (): void => {
    accentReset.disabled = accentPick.value.toLowerCase() === DEFAULT_ACCENT;
  };
  accentShown();

  themePick.addEventListener("change", () => {
    setTheme(themePick.value);
    say(`Theme: ${THEMES[themePick.value]?.label ?? themePick.value}. It is kept for this computer.`);
  });
  accentPick.addEventListener("input", () => {
    setAccent(accentPick.value);
    accentShown();
  });
  accentReset.addEventListener("click", () => {
    accentPick.value = DEFAULT_ACCENT;
    setAccent(DEFAULT_ACCENT);
    accentShown();
    say("Accent back to FormMCP's own colour.");
  });

  const close = (): void => {
    if (box.hidden) return;
    box.hidden = true;
    toggle.setAttribute("aria-expanded", "false");
  };
  toggle.addEventListener("click", () => {
    const show = box.hidden;
    if (show) {
      for (const [panel, button] of OTHERS) {
        const node = find<HTMLElement>(panel);
        if (node && !node.hidden) node.hidden = true;
        find<HTMLElement>(button)?.setAttribute("aria-expanded", "false");
      }
    }
    box.hidden = !show;
    toggle.setAttribute("aria-expanded", String(show));
  });
  for (const [, button] of OTHERS) find<HTMLElement>(button)?.addEventListener("click", close);
}
