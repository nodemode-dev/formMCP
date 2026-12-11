type Invoke = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;
type EntryStatus = { outcome: "none" | "added" | "updated" | "kept" | "off" | "failed"; appimage: boolean; enabled: boolean; path: string };

function find<T extends HTMLElement>(id: string): T | null {
  return document.getElementById(id) as T | null;
}

export function mountDesktopEntry(invoke: Invoke | undefined, say: (text: string) => void): void {
  const row = find<HTMLElement>("menu-row");
  const toggle = find<HTMLButtonElement>("menu-switch");
  const notice = find<HTMLElement>("menu-notice");
  const remove = find<HTMLButtonElement>("menu-notice-remove");
  const close = find<HTMLButtonElement>("menu-notice-close");
  if (!invoke || !row || !toggle || !notice || !remove || !close) return;

  const show = (s: EntryStatus): void => {
    if (row.hidden === s.appimage) row.hidden = !s.appimage;
    toggle.setAttribute("aria-checked", String(s.enabled));
    toggle.disabled = false;
  };
  const set = async (on: boolean): Promise<boolean> => {
    toggle.disabled = true;
    try {
      const s = (await invoke("desktop_entry_set", { on })) as EntryStatus;
      show(s);
      say(on ? (s.outcome === "failed" ? "FormMCP could not be added to the applications menu." : "FormMCP is in your applications menu.") : "FormMCP was taken out of the applications menu; it stays out until you turn this on again.");
      return true;
    } catch (e) {
      toggle.disabled = false;
      say(`Could not change the applications menu: ${String(e)}`);
      return false;
    }
  };

  toggle.addEventListener("click", () => void set(toggle.getAttribute("aria-checked") !== "true"));
  close.addEventListener("click", () => {
    notice.hidden = true;
  });
  remove.addEventListener("click", async () => {
    remove.disabled = true;
    if (await set(false)) notice.hidden = true;
    remove.disabled = false;
  });

  void (invoke("desktop_entry_status") as Promise<EntryStatus>)
    .then((s) => {
      show(s);
      if (s.outcome === "added") notice.hidden = false;
    })
    .catch(() => undefined);
}
