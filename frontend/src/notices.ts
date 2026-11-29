type Invoke = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;

const FALLBACK = "THIRD-PARTY-NOTICES.txt beside the app holds the same text.";

export function mountNotices(invoke: Invoke | undefined): void {
  const toggle = document.getElementById("notices-toggle") as HTMLButtonElement | null;
  const box = document.getElementById("notices");
  const text = document.getElementById("notices-text");
  if (!toggle || !box || !text) return;
  let loaded = false;

  const load = async (): Promise<void> => {
    if (!invoke) {
      text.textContent = `Open the formMCP app to read the notices here. ${FALLBACK}`;
      return;
    }
    try {
      text.textContent = String(await invoke("notices"));
      loaded = true;
    } catch (e) {
      text.textContent = `The notices could not be read: ${String((e as Error).message ?? e)}. ${FALLBACK}`;
    }
  };

  toggle.addEventListener("click", () => {
    const show = box.hidden;
    box.hidden = !show;
    toggle.setAttribute("aria-expanded", String(show));
    if (show && !loaded) void load();
  });
}
