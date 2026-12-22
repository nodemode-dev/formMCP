import { MENUS, accelerator, enabled, inMenu, onCommandsChange, run, shortcutText, type Command } from "./commands";
import { FORM, MAC, OS, OWN_TITLEBAR, type Invoke } from "./platform";

type TauriWindow = {
  minimize(): Promise<void>;
  toggleMaximize(): Promise<void>;
  close(): Promise<void>;
  isMaximized(): Promise<boolean>;
  startDragging(): Promise<void>;
  startResizeDragging(direction: string): Promise<void>;
  onResized(run: () => void): Promise<unknown>;
};

const SVG = "http://www.w3.org/2000/svg";
const ICONS: Record<string, string> = {
  minimize: "M3 8h10",
  maximize: "M3.5 3.5h9v9h-9z",
  restore: "M5.5 5.5h7v7h-7zM3.5 10.5v-7h7",
  close: "M4 4l8 8M12 4l-8 8",
  more: "M8 3.5v.01M8 8v.01M8 12.5v.01",
};
const EDGES: [string, string][] = [["n", "North"], ["s", "South"], ["e", "East"], ["w", "West"], ["ne", "NorthEast"], ["nw", "NorthWest"], ["se", "SouthEast"], ["sw", "SouthWest"]];

function icon(name: string): SVGSVGElement {
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", "0 0 16 16");
  svg.setAttribute("width", "14");
  svg.setAttribute("height", "14");
  svg.setAttribute("aria-hidden", "true");
  const path = document.createElementNS(SVG, "path");
  path.setAttribute("d", ICONS[name]);
  path.setAttribute("fill", "none");
  path.setAttribute("stroke", "currentColor");
  path.setAttribute("stroke-width", name === "more" ? "2.4" : "1.3");
  path.setAttribute("stroke-linecap", "round");
  svg.append(path);
  return svg;
}

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls = "", text = ""): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text) node.textContent = text;
  return node;
}

function tauriWindow(): TauriWindow | null {
  const api = (window as unknown as { __TAURI__?: { window?: { getCurrentWindow?: () => TauriWindow } } }).__TAURI__?.window;
  return api?.getCurrentWindow ? api.getCurrentWindow() : null;
}

let open: { button: HTMLElement; drop: HTMLElement; list: HTMLElement } | null = null;
let back: HTMLElement | null = null;
let barBack: HTMLElement | null = null;
let altLone = false;
let typed = "";
let typedAt = 0;

const MENU_SHARE = 0.75;
const MENU_PAD = 4;

function closeMenu(refocus = true): void {
  if (!open) return;
  const inside = open.drop.contains(document.activeElement);
  const to = back;
  open.drop.remove();
  open.button.setAttribute("aria-expanded", "false");
  open = null;
  back = null;
  if (refocus && inside && to?.isConnected) to.focus();
}

function more(drop: HTMLElement, list: HTMLElement, instant = false): void {
  if (instant) drop.classList.add("no-fade");
  drop.classList.toggle("has-more", list.scrollHeight - list.clientHeight - list.scrollTop > 1);
  if (!instant) return;
  void getComputedStyle(drop.lastElementChild ?? drop).opacity;
  drop.classList.remove("no-fade");
}

const rows = (): HTMLButtonElement[] => (open ? Array.from(open.drop.querySelectorAll<HTMLButtonElement>(".menu-item:not(:disabled)")) : []);
const heads = (): HTMLButtonElement[] => Array.from(document.querySelectorAll<HTMLButtonElement>("#titlebar .menubar-button:not(.appbar-more)"));
const first = (head: HTMLElement): string => (head.textContent ?? "").trim().charAt(0).toLowerCase();

function lone(on: boolean): void {
  altLone = on;
  document.documentElement.classList.toggle("is-menu-mnemonics", on);
}

function asking(): boolean {
  return Array.from(document.querySelectorAll("[aria-modal='true']")).some((box) => !box.closest("[hidden]"));
}

function openHead(head: HTMLButtonElement | undefined): boolean {
  if (!head) return false;
  openMenu(head, inMenu(head.textContent as (typeof MENUS)[number]), false, true);
  return true;
}

function keyClosed(e: KeyboardEvent): boolean {
  if (e.ctrlKey || e.metaKey || asking()) return false;
  const list = heads();
  if (!list.length) return false;
  const at = list.indexOf(document.activeElement as HTMLButtonElement);
  if (at >= 0 && !e.altKey && !e.shiftKey) {
    const go = e.key === "ArrowRight" ? at + 1 : e.key === "ArrowLeft" ? at - 1 : e.key === "Home" ? 0 : e.key === "End" ? list.length - 1 : null;
    if (go !== null) {
      list[(go + list.length) % list.length].focus();
      return true;
    }
    if (["ArrowDown", "ArrowUp", "Enter", " "].includes(e.key)) return openHead(list[at]);
    if (e.key === "Escape") {
      const to = barBack;
      barBack = null;
      if (to?.isConnected && to !== document.body) to.focus();
      else list[at].blur();
      return true;
    }
    if (e.key.length === 1 && openHead(list.find((h) => first(h) === e.key.toLowerCase()))) return true;
  }
  if (e.key === "F10" && !e.altKey && !e.shiftKey) return openHead(list[0]);
  if (!e.altKey || e.shiftKey || !/^Key[A-Z]$/.test(e.code)) return false;
  return openHead(list.find((h) => first(h) === e.code.slice(3).toLowerCase()));
}

function keyOpen(e: KeyboardEvent): boolean {
  if (e.ctrlKey || e.metaKey || e.altKey) return false;
  const list = rows();
  const at = list.indexOf(document.activeElement as HTMLButtonElement);
  const go = e.key === "ArrowDown" ? at + 1 : e.key === "ArrowUp" ? (at < 0 ? -1 : at - 1) : e.key === "Home" ? 0 : e.key === "End" ? -1 : null;
  if (go !== null) {
    if (list.length) list[(go + list.length) % list.length].focus();
    return true;
  }
  if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
    const bar = heads();
    const now = bar.indexOf(open?.button as HTMLButtonElement);
    if (now >= 0) openHead(bar[(now + (e.key === "ArrowRight" ? 1 : -1) + bar.length) % bar.length]);
    return true;
  }
  if (e.key === "Escape" || e.key === "Tab") {
    closeMenu();
    return true;
  }
  if ((e.key === "Enter" || e.key === " ") && at >= 0) {
    list[at].click();
    return true;
  }
  if (e.key.length !== 1 || !/\S/.test(e.key) || e.shiftKey) return false;
  const now = performance.now();
  typed = now - typedAt < 700 ? typed + e.key.toLowerCase() : e.key.toLowerCase();
  typedAt = now;
  const from = typed.length === 1 ? at + 1 : Math.max(0, at);
  list.map((_, k) => list[(from + k) % list.length]).find((row) => (row.firstElementChild?.textContent ?? "").trim().toLowerCase().startsWith(typed))?.focus();
  return true;
}

function mountMenuKeys(): void {
  document.addEventListener("keydown", (e) => {
    if (e.key === "Alt") {
      if (!e.repeat && !open && !asking() && heads().length && !e.ctrlKey && !e.metaKey && !e.shiftKey) lone(true);
      return;
    }
    altLone = false;
    if (!(open ? keyOpen(e) : keyClosed(e))) return;
    e.preventDefault();
    e.stopPropagation();
  }, true);
  document.addEventListener("keyup", (e) => {
    if (e.key !== "Alt") return;
    const alone = altLone;
    lone(false);
    if (!alone || open || asking()) return;
    const list = heads();
    const from = document.activeElement;
    if (from instanceof HTMLElement && !list.includes(from as HTMLButtonElement)) barBack = from;
    if (!list.length) return;
    e.preventDefault();
    list[0].focus();
  }, true);
  document.addEventListener("pointerdown", () => {
    altLone = false;
  }, true);
  window.addEventListener("blur", () => lone(false));
  window.addEventListener("resize", () => closeMenu());
}

function item(c: Command): HTMLButtonElement {
  const b = el("button", "ext-item menu-item");
  b.type = "button";
  b.setAttribute("role", "menuitem");
  b.disabled = !enabled(c);
  b.append(el("span", "menu-item-label", c.label));
  const keys = shortcutText(c.shortcut);
  if (keys) b.append(el("span", "menu-item-keys", keys));
  b.addEventListener("click", () => {
    closeMenu();
    void run(c.id);
  });
  return b;
}

function dropFor(list: Command[], heading = false): HTMLElement {
  const drop = el("div", "ext-menu menu-drop");
  drop.setAttribute("role", "menu");
  const body = el("div", "ext-menu-list");
  let lastMenu = "";
  for (const c of list) {
    if (heading && c.menu !== lastMenu) {
      if (lastMenu) body.append(el("hr", "ext-sep"));
      body.append(el("span", "menu-heading", c.menu));
      lastMenu = c.menu;
    } else if (c.separatorBefore) {
      body.append(el("hr", "ext-sep"));
    }
    body.append(item(c));
  }
  const pill = el("div", "ext-menu-more");
  pill.setAttribute("aria-hidden", "true");
  pill.innerHTML = '<svg viewBox="0 0 12 8"><path d="M1.5 1.5 6 6l4.5-4.5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>';
  drop.append(body, pill);
  return drop;
}

function openMenu(button: HTMLElement, list: Command[], heading = false, keyboard = false): void {
  const from = document.activeElement;
  const to = back ?? (keyboard && from instanceof HTMLElement && !from.closest(".menu-drop") ? from : null);
  closeMenu(false);
  back = to;
  const drop = dropFor(list, heading);
  const body = drop.querySelector<HTMLElement>(".ext-menu-list") as HTMLElement;
  body.addEventListener("scroll", () => more(drop, body), { passive: true });
  drop.style.visibility = "hidden";
  button.after(drop);
  const at = button.getBoundingClientRect();
  const top = Math.round(at.bottom + MENU_PAD);
  drop.style.maxHeight = `${Math.max(0, Math.min(Math.floor(window.innerHeight * MENU_SHARE), window.innerHeight - top - MENU_PAD))}px`;
  const wanted = button.classList.contains("appbar-more") ? at.right - drop.offsetWidth : at.left;
  drop.style.top = `${top}px`;
  drop.style.left = `${Math.round(Math.max(MENU_PAD, Math.min(wanted, window.innerWidth - drop.offsetWidth - MENU_PAD)))}px`;
  more(drop, body, true);
  drop.style.visibility = "";
  button.setAttribute("aria-expanded", "true");
  open = { button, drop, list: body };
  if (keyboard) rows()[0]?.focus({ preventScroll: true });
}

function menubar(): HTMLElement {
  const bar = el("nav", "menubar");
  bar.setAttribute("aria-label", "Menu bar");
  for (const name of MENUS) {
    const wrap = el("span", "menubar-slot");
    const button = el("button", "menubar-button", name);
    button.type = "button";
    button.setAttribute("aria-haspopup", "menu");
    button.setAttribute("aria-expanded", "false");
    button.addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      if (open?.button === button) closeMenu();
      else openMenu(button, inMenu(name));
    });
    button.addEventListener("click", (e) => {
      if (e.detail > 0) return;
      if (open?.button === button) closeMenu();
      else openMenu(button, inMenu(name), false, true);
    });
    button.addEventListener("mouseenter", () => {
      if (open && open.button !== button) openMenu(button, inMenu(name));
    });
    wrap.append(button);
    bar.append(wrap);
  }
  return bar;
}

function controls(win: TauriWindow): HTMLElement {
  const box = el("div", "window-controls");
  const make = (name: string, label: string, act: () => Promise<void>): HTMLButtonElement => {
    const b = el("button", `window-control window-${name}`);
    b.type = "button";
    b.setAttribute("aria-label", label);
    b.title = label;
    b.append(icon(name));
    b.addEventListener("click", () => void act().catch(() => undefined));
    return b;
  };
  const max = make("maximize", "Maximise", () => win.toggleMaximize());
  const shape = max.querySelector("path") as SVGPathElement;
  const sync = (): void => {
    void win.isMaximized().then((on) => {
      const d = on ? ICONS.restore : ICONS.maximize;
      if (shape.getAttribute("d") !== d) shape.setAttribute("d", d);
      const label = on ? "Restore" : "Maximise";
      if (max.title !== label) {
        max.title = label;
        max.setAttribute("aria-label", label);
      }
      document.documentElement.classList.toggle("is-maximized", on);
    }).catch(() => undefined);
  };
  void win.onResized(sync).catch(() => undefined);
  sync();
  box.append(make("minimize", "Minimise", () => win.minimize()), max, make("close", "Close", () => win.close()));
  return box;
}

function draggable(area: HTMLElement, win: TauriWindow): void {
  if (area.dataset.drag) return;
  area.dataset.drag = "on";
  area.addEventListener("mousedown", (e) => {
    if (!document.documentElement.classList.contains("has-titlebar")) return;
    if (e.button !== 0 || (e.target as HTMLElement).closest("button, nav, .window-controls")) return;
    if (e.detail === 2) void win.toggleMaximize().catch(() => undefined);
    else void win.startDragging().catch(() => undefined);
  });
}

function edges(win: TauriWindow): void {
  for (const [side, direction] of EDGES) {
    const edge = el("div", `resize-edge resize-${side}`);
    edge.setAttribute("aria-hidden", "true");
    edge.addEventListener("mousedown", (e) => {
      if (e.button === 0) void win.startResizeDragging(direction).catch(() => undefined);
    });
    document.body.append(edge);
  }
}

function overflow(): HTMLElement {
  const wrap = el("span", "menubar-slot");
  const button = el("button", "menubar-button appbar-more");
  button.type = "button";
  button.setAttribute("aria-label", "More");
  button.setAttribute("aria-haspopup", "menu");
  button.setAttribute("aria-expanded", "false");
  button.append(icon("more"));
  button.addEventListener("click", () => {
    if (open?.button === button) closeMenu();
    else openMenu(button, MENUS.flatMap((m) => inMenu(m)), true);
  });
  wrap.append(button);
  return wrap;
}

function sendNative(invoke: Invoke): void {
  let queued = 0;
  let sent = "";
  const send = (): void => {
    queued = 0;
    const groups = MENUS.map((label) => ({
      label,
      items: inMenu(label).flatMap((c) => {
        const row = { id: c.id, label: c.label, accelerator: accelerator(c.shortcut), enabled: enabled(c) };
        return c.separatorBefore ? [{ separator: true }, row] : [row];
      }),
    }));
    const now = JSON.stringify(groups);
    if (now === sent) return;
    sent = now;
    void invoke("menu_set", { groups }).catch(() => {
      sent = "";
    });
  };
  const later = (): void => {
    if (!queued) queued = window.setTimeout(send, 50);
  };
  onCommandsChange(later);
  new MutationObserver(later).observe(document.body, { subtree: true, attributes: true, attributeFilter: ["disabled", "hidden", "aria-checked"] });
  window.addEventListener("focus", later);
  send();
}

export function mountTitlebar(invoke: Invoke | undefined): void {
  document.addEventListener("mousedown", (e) => {
    if (open && !open.drop.contains(e.target as Node) && !open.button.contains(e.target as Node)) closeMenu();
  });
  mountMenuKeys();
  window.addEventListener("blur", () => closeMenu());
  if (OS === "macos") {
    if (invoke) sendNative(invoke);
    return;
  }
  if (MAC) return;
  const bar = document.getElementById("titlebar");
  if (!bar) return;
  const root = document.documentElement;
  if (OS === "android" && FORM !== "desktop") {
    root.classList.add("has-appbar");
    const title = el("span", "titlebar-title", "FormMCP");
    title.translate = false;
    bar.replaceChildren(title, overflow());
    bar.hidden = false;
    return;
  }
  layout(bar, OWN_TITLEBAR);
}

export function setOwnTitlebar(own: boolean): void {
  const bar = document.getElementById("titlebar");
  if (!bar || OS !== "linux") return;
  closeMenu();
  for (const edge of document.querySelectorAll(".resize-edge")) edge.remove();
  layout(bar, own);
}

function layout(bar: HTMLElement, own: boolean): void {
  const root = document.documentElement;
  const win = own ? tauriWindow() : null;
  root.classList.toggle("has-menurow", !win);
  root.classList.toggle("has-titlebar", !!win);
  if (!win) {
    bar.replaceChildren(menubar());
    bar.hidden = false;
    return;
  }
  const left = el("div", "titlebar-left");
  const mark = el("img", "titlebar-icon");
  mark.src = "/formmcp.png";
  mark.alt = "";
  mark.width = 18;
  mark.height = 18;
  left.append(mark, menubar());
  const title = el("span", "titlebar-title", "FormMCP");
  title.translate = false;
  const right = el("div", "titlebar-right");
  right.append(controls(win));
  bar.replaceChildren(left, title, right);
  bar.hidden = false;
  draggable(bar, win);
  edges(win);
}
