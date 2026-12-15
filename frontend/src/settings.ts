import { DEFAULT_ACCENT, DEFAULT_THEME, THEMES, readChoice, setAccent, setTheme } from "./family-themes";
import { UI_SCALE_EVENT, UI_SCALE_MAX, UI_SCALE_MIN, UI_SCALE_PRESETS, clampScale, readScale, scaleChord, setScale, syncScale, zoomIn, zoomOut, zoomReset } from "./ui-scale";

type Listen = (event: string, run: (e: { payload: unknown }) => void) => Promise<unknown>;

export function mountScaleKeys(): void {
  window.addEventListener("keydown", (event) => {
    if (scaleChord(event)) event.preventDefault();
  });
  const listen = (window as unknown as { __TAURI__?: { event?: { listen?: Listen } } }).__TAURI__?.event?.listen;
  if (!listen) return;
  void listen("formmcp:zoom", ({ payload }) => {
    if (payload === "in") void zoomIn();
    else if (payload === "out") void zoomOut();
    else void zoomReset();
  }).catch(() => undefined);
}

function mountScale(say: (text: string) => void): void {
  const pick = find<HTMLSelectElement>("scale-pick");
  const custom = find<HTMLInputElement>("scale-custom");
  if (!pick || !custom) return;
  const show = (scale: number): void => {
    const preset = UI_SCALE_PRESETS.find((p) => Math.abs(p - scale) < 0.001);
    const value = preset === undefined ? "custom" : String(preset);
    if (pick.value !== value) pick.value = value;
    if (document.activeElement !== custom) custom.value = String(Math.round(scale * 100));
  };
  const apply = (scale: number): void => {
    void setScale(scale).then((now) => say(`Interface size: ${Math.round(now * 100)}%.`)).catch((e) => say(`Could not change the interface size: ${String(e)}`));
  };
  show(readScale());
  void syncScale().then(show);
  document.addEventListener(UI_SCALE_EVENT, (e) => show((e as CustomEvent<{ scale: number }>).detail.scale));
  pick.addEventListener("change", () => {
    if (pick.value === "custom") {
      custom.focus();
      return;
    }
    apply(Number(pick.value));
  });
  custom.addEventListener("change", () => {
    const percent = Number(custom.value);
    if (!Number.isFinite(percent) || custom.value.trim() === "") {
      show(readScale());
      return;
    }
    const scale = clampScale(percent / 100);
    custom.value = String(Math.round(scale * 100));
    apply(scale);
  });
  custom.min = String(UI_SCALE_MIN * 100);
  custom.max = String(UI_SCALE_MAX * 100);
}

const OTHERS: [string, string][] = [["profiles", "profiles-toggle"], ["safety", "safety-toggle"], ["demos", "demos-toggle"], ["dock", "dock-toggle"], ["assistant", "assistant-toggle"]];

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
  mountScale(say);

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
