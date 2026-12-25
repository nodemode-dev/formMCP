import { OS, type Invoke } from "./platform";

type LiveApp = { id: string; installed: boolean; reach: string | null; mcp: boolean; version: string; engine?: string };
type Client = { client: string; state: string; program?: string | null; note: string | null };
type Snapshot = { apps: LiveApp[]; clients: Client[]; formportal: boolean };
type FamilyApp = { id: string; name: string; kind: string };
type Note = { key: string; title: string; text: string; action?: { label: string; run: () => void } };
type Answer = { tools: number; reason: string };
type Options = { invoke: Invoke | undefined; say: (text: string) => void; family: FamilyApp[]; names: Record<string, string> };
export type Home = { snapshot(s: Snapshot): void; clients(list: Client[]): void; http(running: boolean): void };

const SELF = "formmcp";
const WIDTH = "formmcp.homeNav";
const HIDDEN = "formmcp.homeNavHidden";
const NAV_MIN = 180;
const NAV_MAX = 420;
const NAV_DEFAULT = 232;
const NAV_COLLAPSE = 120;
const LIMIT = 20000;

let show: ((page: string) => void) | null = null;
let hidePanel: ((on?: boolean) => void) | null = null;
let check: (() => Promise<void>) | null = null;
let checking = false;

export function showPage(page: string): boolean {
  if (!show) return false;
  show(page);
  return true;
}

export function toggleSidePanel(): void {
  hidePanel?.();
}

export function canCheckApps(): boolean {
  return !!check && !checking;
}

export function checkApps(): void {
  void check?.();
}

export function setCount(page: string, count: number): void {
  setText(document.querySelector(`[data-count="${page}"]`), String(count));
}

function setText(node: Element | null, text: string): void {
  if (node && node.textContent !== text) node.textContent = text;
}

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls: string, text = ""): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  node.className = cls;
  if (text) node.textContent = text;
  return node;
}

function sidePanel(root: HTMLElement): void {
  const bar = root.querySelector<HTMLElement>(".home-seam");
  const nav = root.querySelector<HTMLElement>(".home-nav");
  const hideTab = root.querySelector<HTMLElement>(".home-hide");
  const showTab = root.querySelector<HTMLElement>(".home-show");
  if (!bar || !nav || !hideTab || !showTab) return;
  let width = NAV_DEFAULT;
  const paint = (to: number): void => {
    width = Math.round(Math.max(NAV_MIN, Math.min(NAV_MAX, to)));
    const px = `${width}px`;
    if (root.style.getPropertyValue("--home-nav-w") === px) return;
    root.style.setProperty("--home-nav-w", px);
    bar.setAttribute("aria-valuenow", String(width));
  };
  const save = (): void => {
    try {
      localStorage.setItem(WIDTH, `${width}px`);
      localStorage.setItem(HIDDEN, root.classList.contains("is-nav-hidden") ? "1" : "0");
    } catch {
      return;
    }
  };
  const hide = (on: boolean): void => {
    const inside = nav.contains(document.activeElement) || document.activeElement === bar || document.activeElement === hideTab;
    root.classList.toggle("is-nav-hidden", on);
    if (on && inside) showTab.focus({ preventScroll: true });
    save();
  };
  hidePanel = (on = !root.classList.contains("is-nav-hidden")) => hide(on);
  try {
    const kept = parseFloat(localStorage.getItem(WIDTH) ?? "");
    if (Number.isFinite(kept)) paint(kept);
    root.classList.toggle("is-nav-hidden", localStorage.getItem(HIDDEN) === "1");
  } catch {
    root.classList.remove("is-nav-hidden");
  }
  hideTab.addEventListener("click", () => hide(true));
  showTab.addEventListener("click", () => {
    hide(false);
    hideTab.focus({ preventScroll: true });
  });
  bar.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    e.preventDefault();
    bar.setPointerCapture(e.pointerId);
    const from = e.clientX;
    const start = nav.getBoundingClientRect().width || width;
    bar.classList.add("is-dragging");
    const end = (): void => {
      bar.classList.remove("is-dragging");
      bar.removeEventListener("pointermove", move);
      bar.removeEventListener("pointerup", end);
      bar.removeEventListener("pointercancel", end);
      save();
    };
    const move = (now: PointerEvent): void => {
      const to = start + now.clientX - from;
      if (to >= NAV_COLLAPSE) {
        paint(to);
        return;
      }
      paint(start);
      end();
      hide(true);
    };
    bar.addEventListener("pointermove", move);
    bar.addEventListener("pointerup", end);
    bar.addEventListener("pointercancel", end);
  });
  bar.addEventListener("dblclick", () => {
    paint(NAV_DEFAULT);
    save();
  });
  bar.addEventListener("keydown", (e) => {
    const step = e.shiftKey ? 32 : 8;
    const to = e.key === "ArrowRight" ? width + step : e.key === "ArrowLeft" ? width - step : e.key === "Home" ? NAV_MIN : e.key === "End" ? NAV_MAX : e.key === "Enter" ? NAV_DEFAULT : NaN;
    if (Number.isNaN(to)) return;
    e.preventDefault();
    paint(to);
    save();
  });
}

function pages(root: HTMLElement): void {
  const main = root.querySelector<HTMLElement>(".home-main");
  const all = Array.from(root.querySelectorAll<HTMLElement>("[data-page]"));
  if (!main || !all.length) return;
  let now = "start";
  show = (page) => {
    if (!all.some((p) => p.dataset.page === page)) return;
    const moved = page !== now;
    const lost = moved && main.contains(document.activeElement);
    now = page;
    for (const p of all) {
      const on = p.dataset.page === page;
      if (p.hidden === on) p.hidden = !on;
      for (const sheet of p.querySelectorAll<HTMLElement>("[data-sheet]")) if (sheet.hidden === on) sheet.hidden = !on;
    }
    for (const b of root.querySelectorAll<HTMLElement>(".home-nav [data-go], .home-narrow [data-go]")) {
      const on = b.dataset.go === page;
      if (on) b.setAttribute("aria-current", "page");
      else b.removeAttribute("aria-current");
      if (b.hasAttribute("aria-expanded")) b.setAttribute("aria-expanded", String(on));
    }
    if (!moved) return;
    main.scrollTop = 0;
    if (lost) main.focus({ preventScroll: true });
    if (page === "activity") {
      const log = document.getElementById("log");
      if (log) log.scrollTop = log.scrollHeight;
    }
  };
  root.addEventListener("click", (e) => {
    const at = (e.target as Element).closest<HTMLElement>("[data-go]");
    if (!at) return;
    const page = at.dataset.go ?? "";
    const row = root.querySelector<HTMLElement>(`.home-nav [data-go="${page}"]`);
    if (row && row !== at) row.click();
    else show?.(page);
  });
}

function greeting(): string {
  const hour = new Date().getHours();
  return hour < 5 || hour >= 18 ? "Good evening" : hour < 12 ? "Good morning" : "Good afternoon";
}

export function mountHome(o: Options): Home {
  const root = document.getElementById("home");
  const grid = document.getElementById("home-apps");
  const none = document.getElementById("home-none");
  const noteList = document.getElementById("home-notes");
  const noteLine = document.getElementById("home-notes-line");
  if (!root || !grid || !none || !noteList || !noteLine) return { snapshot: () => undefined, clients: () => undefined, http: () => undefined };

  sidePanel(root);
  pages(root);
  const title = document.getElementById("home-title");
  setText(title, greeting());
  window.addEventListener("focus", () => setText(title, greeting()));
  setCount("apps", o.family.length);
  document.getElementById("home-local")?.addEventListener("click", () => o.say("FormMCP's settings, secrets and activity log stay on this computer, and it answers only on this computer."));
  root.querySelector("[data-prefs]")?.addEventListener("click", () => document.getElementById("settings-toggle")?.click());

  const httpButton = document.getElementById("home-http") as HTMLButtonElement | null;
  const portalButton = document.getElementById("home-portal") as HTMLButtonElement | null;
  const checkButtons = Array.from(root.querySelectorAll<HTMLButtonElement>("[data-check]"));
  httpButton?.addEventListener("click", () => document.getElementById("http-toggle")?.click());
  portalButton?.addEventListener("click", () => void o.invoke?.("open_portal").catch((e) => o.say(String(e))));
  if (portalButton) portalButton.disabled = !o.invoke;
  if (OS === "android") {
    if (portalButton) portalButton.hidden = true;
    for (const b of checkButtons) b.hidden = true;
    setText(root.querySelector(".home-hero-sub"), "Agents in Termux on this device reach FormMCP over HTTP. Start HTTP, then use Copy setup in Clients: it gives the address, the token and a ready Claude Code line.");
    setText(noteLine, "Anything on this device that needs you shows up here.");
  }

  const family = new Map(o.family.map((a) => [a.id, a]));
  const cards = new Map<string, HTMLButtonElement>();
  const clients = new Map<string, Client>();
  const answers = new Map<string, Answer>();
  const notes = new Map<string, { li: HTMLLIElement; title: HTMLElement; text: HTMLElement; button: HTMLButtonElement; run?: () => void }>();
  let last: Snapshot | null = null;

  const servers = (): LiveApp[] => (last?.apps ?? []).filter((a) => a.installed && a.mcp && a.reach && a.id !== SELF);

  const fit = (): void => {
    const columns = getComputedStyle(grid).gridTemplateColumns.split(" ").length;
    Array.from(grid.children).forEach((card, i) => {
      if ((card as HTMLElement).hidden !== i >= columns) (card as HTMLElement).hidden = i >= columns;
    });
  };
  new ResizeObserver(fit).observe(grid);

  const stateOf = (a: LiveApp): string => {
    const known = answers.get(a.id);
    if (known) return known.reason ? "Its MCP server did not start" : `Answers with ${known.tools} tools`;
    if (a.engine) return "Its engine answers on this device";
    if (!a.mcp) return "No MCP server yet";
    if (a.id === SELF) return "This app";
    return a.reach ? "MCP server ready" : "Not reachable here";
  };

  const showApps = (): void => {
    if (!last) return;
    const here = last.apps.filter((a) => a.installed && family.has(a.id));
    const seen = new Set(here.map((a) => a.id));
    for (const node of grid.querySelectorAll(".is-skeleton")) node.remove();
    for (const [id, card] of cards) {
      if (seen.has(id)) continue;
      card.remove();
      cards.delete(id);
    }
    here.forEach((a, i) => {
      const app = family.get(a.id) as FamilyApp;
      let card = cards.get(a.id);
      if (!card) {
        card = el("button", "home-card");
        card.type = "button";
        const name = el("span", "home-card-name", app.name);
        name.translate = false;
        card.append(name, el("span", "home-card-version"), el("span", "home-card-kind", app.kind), el("span", "home-card-state"));
        card.addEventListener("click", () => {
          showPage("apps");
          const row = document.querySelector<HTMLElement>(`.app[data-app="${a.id}"]`);
          if (row?.hidden) document.querySelector<HTMLButtonElement>('.chip[data-filter="all"]')?.click();
          row?.scrollIntoView({ block: "center" });
          row?.focus({ preventScroll: true });
        });
        cards.set(a.id, card);
      }
      setText(card.querySelector(".home-card-version"), a.version);
      setText(card.querySelector(".home-card-state"), stateOf(a));
      card.classList.toggle("is-fail", !!answers.get(a.id)?.reason);
      if (grid.children[i] !== card) grid.insertBefore(card, grid.children[i] ?? null);
    });
    grid.hidden = here.length === 0;
    none.hidden = here.length > 0;
    fit();
  };

  const wanted = (): Note[] => {
    const out: Note[] = [];
    const toClients = { label: "Open Clients", run: () => void showPage("clients") };
    for (const c of clients.values()) {
      const name = o.names[c.client] ?? c.client;
      if (c.state === "missing") out.push({ key: `client:${c.client}`, title: name, text: c.program ? `It is set to start FormMCP from ${c.program}, which is no longer there.` : "It is set to start FormMCP from a place that is no longer there.", action: toClients });
      if (c.state === "unknown") out.push({ key: `client:${c.client}`, title: name, text: c.note ?? "FormMCP cannot read what it says about its FormMCP entry.", action: toClients });
      if (c.state === "taken") out.push({ key: `client:${c.client}`, title: name, text: c.note ?? "Another MCP server uses FormMCP's name in its settings.", action: toClients });
    }
    if (last && !last.formportal && OS !== "android") out.push({ key: "formportal", title: "FormPortal", text: "It was not found on this computer. FormPortal installs the Form apps and starts their MCP servers." });
    for (const a of last?.apps ?? []) {
      const name = family.get(a.id)?.name ?? a.id;
      const known = answers.get(a.id);
      if (known?.reason) out.push({ key: `app:${a.id}`, title: name, text: known.reason, action: { label: "Check again", run: () => void run([a.id]) } });
      else if (last?.formportal && OS !== "android" && a.installed && a.mcp && !a.reach && a.id !== SELF) out.push({ key: `app:${a.id}`, title: name, text: "It is installed, but FormMCP found no FormPortal program to start its MCP server with." });
    }
    return out;
  };

  const showNotes = (): void => {
    const list = wanted();
    const seen = new Set(list.map((n) => n.key));
    for (const [key, row] of notes) {
      if (seen.has(key)) continue;
      row.li.remove();
      notes.delete(key);
    }
    list.forEach((n, i) => {
      let row = notes.get(n.key);
      if (!row) {
        const li = el("li", "home-note");
        const name = el("span", "home-note-title");
        name.translate = false;
        const text = el("span", "home-note-text");
        const button = el("button", "btn btn-small");
        button.type = "button";
        button.addEventListener("click", () => notes.get(n.key)?.run?.());
        li.append(name, text, button);
        row = { li, title: name, text, button };
        notes.set(n.key, row);
      }
      row.run = n.action?.run;
      setText(row.title, n.title);
      setText(row.text, n.text);
      setText(row.button, n.action?.label ?? "");
      row.button.hidden = !n.action;
      row.button.disabled = checking && n.key.startsWith("app:");
      if (noteList.children[i] !== row.li) noteList.insertBefore(row.li, noteList.children[i] ?? null);
    });
    noteList.hidden = list.length === 0;
  };

  const busy = (on: boolean): void => {
    checking = on;
    for (const b of checkButtons) b.disabled = on || !check;
  };

  const ask = async (id: string): Promise<Answer> => {
    let timer = 0;
    const late = new Promise<never>((_, no) => {
      timer = window.setTimeout(() => no(new Error("It did not answer within 20 seconds.")), LIMIT);
    });
    try {
      const got = (await Promise.race([o.invoke?.("tool_load", { id }), late])) as { tools?: unknown[] } | undefined;
      return { tools: got?.tools?.length ?? 0, reason: "" };
    } catch (e) {
      return { tools: 0, reason: String((e as Error)?.message ?? e) };
    } finally {
      window.clearTimeout(timer);
    }
  };

  const run = async (ids?: string[]): Promise<void> => {
    if (checking || !o.invoke || !last) return;
    const list = servers().filter((a) => !ids || ids.includes(a.id));
    if (!list.length) {
      setText(noteLine, "No Form app with an MCP server is installed and reachable here, so there was nothing to check.");
      return;
    }
    busy(true);
    for (const [i, a] of list.entries()) {
      setText(noteLine, `Checking ${family.get(a.id)?.name ?? a.id}, ${i + 1} of ${list.length}`);
      answers.set(a.id, await ask(a.id));
      showApps();
      showNotes();
    }
    busy(false);
    const all = servers();
    const failed = all.filter((a) => answers.get(a.id)?.reason).length;
    const asked = all.filter((a) => answers.has(a.id)).length;
    setText(noteLine, failed ? `${failed} of ${asked} installed apps with an MCP server did not start. The reason is beside each.` : `${asked === 1 ? "The one installed app" : `All ${asked} installed apps`} with an MCP server answered.`);
    showNotes();
  };

  if (o.invoke && OS !== "android") check = () => run();
  busy(false);
  for (const b of checkButtons) {
    b.addEventListener("click", () => {
      noteLine.scrollIntoView({ block: "nearest" });
      void run();
    });
  }
  if (!o.invoke) {
    for (const node of grid.querySelectorAll(".is-skeleton")) node.remove();
    grid.hidden = true;
    none.hidden = false;
    setText(none, "Open the FormMCP app to see the Form apps on this computer.");
    setText(noteLine, "Open the FormMCP app to see what needs attention on this computer.");
  }

  const showClients = (list: Client[]): void => {
    for (const c of list) {
      clients.set(c.client, c);
      root.querySelector(`[data-chip="${c.client}"]`)?.classList.toggle("is-on", c.state === "connected");
    }
    setCount("clients", Array.from(clients.values()).filter((c) => c.state === "connected").length);
    showNotes();
  };

  return {
    snapshot(s) {
      last = s;
      showApps();
    },
    clients: showClients,
    http(running) {
      if (!httpButton) return;
      setText(httpButton.querySelector("span"), running ? "Stop HTTP" : "Start HTTP");
      httpButton.disabled = !o.invoke;
    },
  };
}
