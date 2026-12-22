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
  const nodes = new Map<string, { li: HTMLLIElement; name: HTMLSpanElement; what: HTMLSpanElement; hint: HTMLElement; button: HTMLButtonElement }>();
  const setText = (node: HTMLElement, text: string): void => {
    if (node.textContent !== text) node.textContent = text;
  };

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
    const seen = new Set<string>();
    for (const r of list) {
      seen.add(r.id);
      let node = nodes.get(r.id);
      if (!node) {
        const li = el("li", "profile-row dock-row");
        const name = el("span", "profile-name");
        const what = el("span", "profile-what");
        const hint = el("code", "dock-hint");
        const button = el("button", "btn btn-small");
        button.type = "button";
        button.addEventListener("click", () => {
          const now = rows.find((x) => x.id === r.id);
          if (now) void start(now);
        });
        li.append(name, what, hint, button);
        node = { li, name, what, hint, button };
        nodes.set(r.id, node);
      }
      setText(node.name, r.label);
      setText(node.what, r.found ? r.note ?? (r.how === "providers" ? "In FormMCP's assistant" : r.program ?? "") : "");
      setText(node.hint, r.found ? "" : r.hint);
      if (node.hint.title !== r.hint) node.hint.title = r.hint;
      setText(node.button, r.how === "providers" ? "Choose" : "Start");
      if (node.what.hidden !== !r.found) node.what.hidden = !r.found;
      if (node.button.hidden !== !r.found) node.button.hidden = !r.found;
      if (node.hint.hidden !== r.found) node.hint.hidden = r.found;
      node.li.classList.toggle("is-missing", !r.found);
      const home = r.found ? found : missing;
      if (node.li.parentElement !== home) home.append(node.li);
    }
    for (const [id, node] of nodes) {
      if (!seen.has(id)) {
        node.li.remove();
        nodes.delete(id);
      }
    }
    const lacking = list.some((r) => !r.found);
    if (missingHead.hidden === lacking) missingHead.hidden = !lacking;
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
  else if (!toggle.dataset.go) toggle.disabled = true;
}
