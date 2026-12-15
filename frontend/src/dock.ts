import { register, type Command } from "./commands";
import { OS, engineCall, type Invoke } from "./platform";

type DockRow = { id: string; label: string; found: boolean; program?: string | null; hint: string; how: string; note?: string };

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls = "", text = ""): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text) node.textContent = text;
  return node;
}

export function mountDock(invoke: Invoke | undefined, say: (text: string) => void, openProviders: () => void, openSetup: () => void): void {
  const toggle = document.getElementById("dock-toggle") as HTMLButtonElement | null;
  const box = document.getElementById("dock") as HTMLElement | null;
  const found = document.getElementById("dock-found") as HTMLUListElement | null;
  const missing = document.getElementById("dock-missing") as HTMLUListElement | null;
  const missingHead = document.getElementById("dock-missing-head") as HTMLElement | null;
  if (!toggle || !box || !found || !missing || !missingHead) return;
  let rows: DockRow[] = [];

  const start = async (row: DockRow): Promise<void> => {
    if (row.how === "providers") {
      openProviders();
      return;
    }
    try {
      const done = (await engineCall(invoke, "dock_start", { id: row.id })) as { done: string; note?: string };
      say(done.note ?? (done.done === "terminal" ? `${row.label} started in a new terminal window.` : `${row.label} opened.`));
    } catch (e) {
      say(`Could not start ${row.label}: ${String((e as Error).message ?? e)}`);
    }
  };

  const terminal = async (): Promise<void> => {
    try {
      await engineCall(invoke, "dock_start", { id: "terminal" });
      say("A terminal opened in your home folder.");
    } catch (e) {
      say(`Could not open a terminal: ${String((e as Error).message ?? e)}`);
    }
  };

  const show = (list: DockRow[]): void => {
    rows = list;
    const have = list.filter((r) => r.found);
    const lack = list.filter((r) => !r.found);
    found.replaceChildren(...have.map((r) => {
      const li = el("li", "profile-row dock-row");
      li.append(el("span", "profile-name", r.label));
      li.append(el("span", "profile-what", r.note ?? (r.how === "providers" ? "In FormMCP's assistant" : r.program ?? "")));
      const b = el("button", "btn btn-small", r.how === "providers" ? "Choose" : "Start");
      b.type = "button";
      b.addEventListener("click", () => void start(r));
      li.append(b);
      return li;
    }));
    missingHead.hidden = lack.length === 0;
    missing.replaceChildren(...lack.map((r) => {
      const li = el("li", "profile-row dock-row is-missing");
      li.append(el("span", "profile-name", r.label));
      const hint = el("code", "dock-hint", r.hint);
      hint.title = r.hint;
      li.append(hint);
      return li;
    }));
    const entries: Command[] = list.map((r) => ({
      id: `agents.${r.id}`,
      label: r.how === "providers" ? r.label : `Start ${r.label}`,
      menu: "Agents",
      assistant: false,
      enabled: () => rows.find((x) => x.id === r.id)?.found === true,
      run: () => start(r),
    }));
    register(entries);
  };

  const refresh = async (): Promise<void> => {
    try {
      show((await engineCall(invoke, "dock")) as DockRow[]);
    } catch (e) {
      say(`Could not look for agents: ${String((e as Error).message ?? e)}`);
    }
  };

  register([
    { id: "agents.terminal", label: OS === "android" ? "Open Termux" : "Open Terminal", menu: "Agents", separatorBefore: true, order: 10, enabled: () => !!invoke, run: terminal },
    { id: "agents.setup", label: "Agent Activity and Setup", menu: "Agents", order: 11, run: openSetup },
  ]);
  document.getElementById("dock-terminal")?.addEventListener("click", () => void terminal());
  document.getElementById("dock-setup")?.addEventListener("click", openSetup);
  toggle.addEventListener("click", () => {
    const opening = box.hidden;
    box.hidden = !opening;
    toggle.setAttribute("aria-expanded", String(opening));
    if (opening) void refresh();
  });
  if (invoke) void refresh();
  else toggle.disabled = true;
}
