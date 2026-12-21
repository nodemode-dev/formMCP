import { mountShortcuts, register, run, type Command } from "./commands";
import { DEMOS } from "./demos";
import { MAC, OS, engineCall, type Invoke } from "./platform";
import { openSettings } from "./settings";
import { setOwnTitlebar } from "./titlebar";
import { zoomIn, zoomOut, zoomReset } from "./ui-scale";

type TauriWindow = { minimize(): Promise<void>; toggleMaximize(): Promise<void>; close(): Promise<void> };
type Listen = (event: string, run: (e: { payload: unknown }) => void) => Promise<unknown>;

function click(id: string): () => void {
  return () => document.getElementById(id)?.click();
}

function openPanel(toggleId: string, panelId: string): () => void {
  return () => {
    const panel = document.getElementById(panelId);
    if (panel?.hidden) document.getElementById(toggleId)?.click();
    panel?.scrollIntoView({ block: "nearest" });
  };
}

function edit(command: string): () => void {
  return () => {
    document.execCommand(command);
  };
}

function currentWindow(): TauriWindow | null {
  const api = (window as unknown as { __TAURI__?: { window?: { getCurrentWindow?: () => TauriWindow } } }).__TAURI__?.window;
  return api?.getCurrentWindow ? api.getCurrentWindow() : null;
}

export function mountMenus(invoke: Invoke | undefined, say: (text: string) => void): void {
  const win = currentWindow();
  const desktop = !!win;
  const list: Command[] = [
    { id: "file.settings", label: "Settings", menu: "File", shortcut: "Mod+,", run: () => openSettings() },
    { id: "file.profiles", label: "Profiles", menu: "File", enabled: () => !(document.getElementById("profiles-toggle") as HTMLButtonElement | null)?.disabled, run: openPanel("profiles-toggle", "profiles") },
    { id: "file.safety", label: "Safety", menu: "File", enabled: () => !(document.getElementById("safety-toggle") as HTMLButtonElement | null)?.disabled, run: openPanel("safety-toggle", "safety") },
    { id: "file.portal", label: "Open FormPortal", menu: "File", separatorBefore: true, enabled: () => !!invoke && OS !== "android", run: () => invoke?.("open_portal").catch((e) => say(String(e))) },
    { id: "file.quit", label: "Quit", menu: "File", shortcut: MAC ? undefined : "Mod+Q", separatorBefore: true, assistant: false, enabled: () => desktop && !MAC, run: () => win?.close() },
    { id: "edit.undo", label: "Undo", menu: "Edit", shortcut: "Mod+Z", assistant: false, run: edit("undo") },
    { id: "edit.redo", label: "Redo", menu: "Edit", shortcut: "Mod+Shift+Z", assistant: false, run: edit("redo") },
    { id: "edit.cut", label: "Cut", menu: "Edit", shortcut: "Mod+X", separatorBefore: true, assistant: false, run: edit("cut") },
    { id: "edit.copy", label: "Copy", menu: "Edit", shortcut: "Mod+C", assistant: false, run: edit("copy") },
    { id: "edit.paste", label: "Paste", menu: "Edit", shortcut: "Mod+V", assistant: false, run: () => navigator.clipboard?.readText().then((t) => document.execCommand("insertText", false, t)).catch(() => undefined) },
    { id: "edit.select-all", label: "Select All", menu: "Edit", shortcut: "Mod+A", assistant: false, run: edit("selectAll") },
    { id: "view.all", label: "Show Every App", menu: "View", run: () => document.querySelector<HTMLButtonElement>('.chip[data-filter="all"]')?.click() },
    { id: "view.mcp", label: "Show Apps with an MCP Server", menu: "View", run: () => document.querySelector<HTMLButtonElement>('.chip[data-filter="mcp"]')?.click() },
    { id: "view.zoom-in", label: "Zoom In", menu: "View", shortcut: "Mod+=", separatorBefore: true, run: () => zoomIn() },
    { id: "view.zoom-out", label: "Zoom Out", menu: "View", shortcut: "Mod+-", run: () => zoomOut() },
    { id: "view.zoom-reset", label: "Actual Size", menu: "View", shortcut: "Mod+0", run: () => zoomReset() },
    { id: "view.activity", label: "Activity", menu: "View", separatorBefore: true, run: () => document.querySelector(".log")?.scrollIntoView({ block: "start" }) },
    { id: "agents.http", label: "Start or Stop HTTP", menu: "Agents", order: 9, separatorBefore: true, enabled: () => !(document.getElementById("http-toggle") as HTMLButtonElement | null)?.disabled, run: click("http-toggle") },
    { id: "window.minimize", label: "Minimise", menu: "Window", shortcut: MAC ? "Mod+M" : undefined, assistant: false, enabled: () => desktop, run: () => win?.minimize() },
    { id: "window.maximize", label: MAC ? "Zoom" : "Maximise or Restore", menu: "Window", assistant: false, enabled: () => desktop, run: () => win?.toggleMaximize() },
    { id: "window.close", label: "Close Window", menu: "Window", shortcut: MAC ? "Mod+W" : undefined, separatorBefore: true, assistant: false, enabled: () => desktop, run: () => win?.close() },
    ...DEMOS.map((d): Command => ({ id: `help.demo-${d.id}`, label: `Demo: ${d.title}`, menu: "Help", run: () => document.querySelector<HTMLButtonElement>(`[data-demo-open="${d.id}"]`)?.click() })),
    { id: "help.about", label: "About and Licences", menu: "Help", separatorBefore: true, run: openPanel("notices-toggle", "notices") },
  ];
  register(list);
  mountShortcuts((shortcut) => !/^Mod\+(Z|Shift\+Z|X|C|V|A|=|-|0)$/.test(shortcut) && !(MAC && desktop));
  const listen = (window as unknown as { __TAURI__?: { event?: { listen?: Listen } } }).__TAURI__?.event?.listen;
  if (listen) {
    void listen("formmcp:command", ({ payload }) => void run(String(payload))).catch(() => undefined);
  }
  mountTitlebarSetting(invoke, say);
}

function mountTitlebarSetting(invoke: Invoke | undefined, say: (text: string) => void): void {
  const row = document.getElementById("titlebar-row");
  const sw = document.getElementById("titlebar-switch") as HTMLButtonElement | null;
  if (!row || !sw || OS !== "linux" || !invoke) return;
  row.hidden = false;
  void engineCall(invoke, "titlebar_get").then((v) => {
    sw.setAttribute("aria-checked", String((v as { desktop: boolean }).desktop));
    sw.disabled = false;
  }).catch(() => undefined);
  sw.addEventListener("click", async () => {
    const desktop = sw.getAttribute("aria-checked") !== "true";
    sw.disabled = true;
    try {
      await invoke("titlebar_set", { desktop });
      sw.setAttribute("aria-checked", String(desktop));
      setOwnTitlebar(!desktop);
      say(desktop ? "The desktop's titlebar is on; the menus have their own row under it." : "FormMCP draws its own titlebar with the menus in it.");
    } catch (e) {
      say(`Could not change the titlebar: ${String((e as Error).message ?? e)}`);
    } finally {
      sw.disabled = false;
    }
  });
}
