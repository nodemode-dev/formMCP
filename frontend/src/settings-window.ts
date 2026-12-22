type Section = { id: string; label: string; mark: string; rows: string[] };
type Held = { tab: HTMLButtonElement; sec: HTMLElement; body: HTMLElement; head: HTMLButtonElement };

const SVG = "http://www.w3.org/2000/svg";
const GEAR = "M19.14 12.94c.04-.31.06-.63.06-.94 0-.31-.02-.63-.06-.94l2.03-1.58c.18-.14.23-.41.12-.61l-1.92-3.32c-.12-.22-.37-.29-.59-.22l-2.39.96c-.5-.38-1.03-.7-1.62-.94l-.36-2.54c-.04-.24-.24-.41-.48-.41h-3.84c-.24 0-.43.17-.47.41l-.36 2.54c-.59.24-1.13.57-1.62.94l-2.39-.96c-.22-.08-.47 0-.59.22L2.74 8.87c-.12.21-.08.47.12.61l2.03 1.58c-.04.31-.06.63-.06.94s.02.63.06.94l-2.03 1.58c-.18.14-.23.41-.12.61l1.92 3.32c.12.22.37.29.59.22l2.39-.96c.5.38 1.03.7 1.62.94l.36 2.54c.05.24.24.41.48.41h3.84c.24 0 .44-.17.47-.41l.36-2.54c.59-.24 1.13-.56 1.62-.94l2.39.96c.22.08.47 0 .59-.22l1.92-3.32c.12-.22.07-.47-.12-.61l-2.01-1.58zM12 15.6c-1.98 0-3.6-1.62-3.6-3.6s1.62-3.6 3.6-3.6 3.6 1.62 3.6 3.6-1.62 3.6-3.6 3.6z";
const RAIL_KEY = "formmcp.prefsRailCollapsed";
const SPOT_KEY = "formmcp.dialogSpots";
const SECTIONS: Section[] = [
  { id: "look", label: "Look", mark: "M12 3a9 9 0 1 0 0 18zM12 3a9 9 0 0 1 0 18", rows: ["theme-pick", "scale-pick"] },
  { id: "window", label: "Window", mark: "M4 5h16v14H4zM4 9.5h16", rows: ["titlebar-switch", "menu-switch"] },
  { id: "assistant", label: "Assistant", mark: "M4 5h16v11H11l-4.5 4V16H4z", rows: ["assistant-switch", "provider-pick", "provider-key", "custom-name"] },
];

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls: string, text = ""): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  node.className = cls;
  if (text) node.textContent = text;
  return node;
}

function drawn(d: string, size: number, filled = false): SVGSVGElement {
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("width", String(size));
  svg.setAttribute("height", String(size));
  svg.setAttribute("aria-hidden", "true");
  const path = document.createElementNS(SVG, "path");
  path.setAttribute("d", d);
  path.setAttribute("fill", filled ? "currentColor" : "none");
  if (!filled) {
    path.setAttribute("stroke", "currentColor");
    path.setAttribute("stroke-width", "1.6");
    path.setAttribute("stroke-linecap", "round");
    path.setAttribute("stroke-linejoin", "round");
  }
  svg.append(path);
  return svg;
}

const kept = (key: string): string | null => {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
};
const keep = (key: string, value: string): void => {
  try {
    localStorage.setItem(key, value);
  } catch {
    return;
  }
};

function spot(): { x: number; y: number } | null {
  try {
    const held = (JSON.parse(kept(SPOT_KEY) ?? "null") as { settings?: { x?: unknown; y?: unknown } } | null)?.settings;
    return typeof held?.x === "number" && typeof held.y === "number" ? { x: held.x, y: held.y } : null;
  } catch {
    return null;
  }
}

export class SettingsWindow {
  private readonly scrim = el("div", "set-scrim");
  private readonly frame = el("div", "set-window");
  private readonly head = el("header", "set-head");
  private readonly pages = el("div", "set-pages");
  private readonly rail = el("div", "set-rail");
  private readonly nav = el("nav", "set-nav");
  private readonly fold = el("button", "set-fold");
  private readonly port = el("span", "set-port");
  private readonly shade = document.createElementNS(SVG, "path");
  private readonly line = document.createElementNS(SVG, "path");
  private readonly held = new Map<string, Held>();
  private current = "";
  private opener: HTMLElement | null = null;
  private offset = { x: 0, y: 0 };
  private wire = "";
  private portY = -1;
  private wireRaf = 0;
  private spyRaf = 0;
  private muted = 0;

  constructor(private readonly toggle: HTMLButtonElement, note: HTMLElement | null) {
    this.scrim.hidden = true;
    this.frame.setAttribute("role", "dialog");
    this.frame.setAttribute("aria-modal", "true");
    this.frame.tabIndex = -1;
    this.frame.setAttribute("aria-labelledby", "set-title");
    const mark = el("span", "set-headicon");
    mark.append(drawn(GEAR, 16, true));
    const title = el("h2", "set-title", "Preferences");
    title.id = "set-title";
    const x = el("button", "set-x");
    x.type = "button";
    x.title = "Close";
    x.setAttribute("aria-label", "Close");
    x.append(drawn("M6 6l12 12M18 6L6 18", 14));
    x.addEventListener("click", () => this.close());
    this.head.append(mark, title, x);

    this.nav.setAttribute("role", "tablist");
    this.nav.setAttribute("aria-orientation", "vertical");
    this.nav.setAttribute("aria-label", "Preferences sections");
    if (note) this.pages.append(note);
    for (const section of SECTIONS) this.add(section);

    const foot = el("footer", "set-foot");
    const done = el("button", "btn", "Done");
    done.type = "button";
    done.addEventListener("click", () => this.close());
    foot.append(done);

    this.fold.type = "button";
    this.fold.append(drawn("M11 6l-6 6 6 6M19 6l-6 6 6 6", 16));
    this.fold.addEventListener("click", () => this.setRail(!this.frame.classList.contains("is-rail-collapsed"), true));
    this.rail.append(this.nav, this.fold);
    const wire = document.createElementNS(SVG, "svg");
    wire.setAttribute("class", "set-wire");
    wire.setAttribute("aria-hidden", "true");
    this.shade.setAttribute("class", "set-wire-shade");
    this.line.setAttribute("class", "set-wire-line");
    wire.append(this.shade, this.line);
    this.port.setAttribute("aria-hidden", "true");
    this.frame.append(this.head, this.pages, foot, this.rail, wire, this.port);
    this.scrim.append(this.frame);
    document.body.append(this.scrim);
    this.setRail(kept(RAIL_KEY) === "1", false);
    this.listen();
  }

  get shown(): boolean {
    return !this.scrim.hidden;
  }

  private add(section: Section): void {
    const rows = section.rows.map((id) => document.getElementById(id)?.closest<HTMLElement>(".safety-row")).filter((row): row is HTMLElement => !!row);
    if (!rows.length) return;
    const tab = el("button", "set-tab");
    tab.type = "button";
    tab.title = section.label;
    tab.setAttribute("role", "tab");
    tab.setAttribute("aria-selected", "false");
    tab.tabIndex = -1;
    const icon = el("span", "set-tabicon");
    icon.append(drawn(section.mark, 18));
    tab.append(icon, el("span", "set-tablabel", section.label));
    const sec = el("section", "set-sec settings");
    sec.dataset.section = section.id;
    sec.setAttribute("role", "tabpanel");
    const head = el("button", "set-sechead");
    head.type = "button";
    head.setAttribute("aria-expanded", "true");
    const secIcon = el("span", "set-tabicon");
    secIcon.append(drawn(section.mark, 16));
    const chev = el("span", "set-chev");
    chev.append(drawn("M6 9l6 6 6-6", 14));
    head.append(secIcon, el("span", "set-seclabel", section.label), chev);
    const body = el("div", "set-secbody");
    body.append(...rows);
    sec.append(head, body);
    head.addEventListener("click", () => this.foldSection(section.id));
    tab.addEventListener("click", () => {
      this.mark(section.id);
      this.scrollTo(section.id);
    });
    this.held.set(section.id, { tab, sec, body, head });
    this.nav.append(tab);
    this.pages.append(sec);
    const usable = (): void => {
      const none = rows.every((row) => row.hidden);
      if (sec.hidden === none) return;
      sec.hidden = none;
      tab.hidden = none;
      this.queueWire();
    };
    usable();
    const watch = new MutationObserver(usable);
    for (const row of rows) watch.observe(row, { attributes: true, attributeFilter: ["hidden"] });
  }

  private tabs(): HTMLButtonElement[] {
    return Array.from(this.held.values()).map((h) => h.tab).filter((t) => !t.hidden);
  }

  private listen(): void {
    this.pages.addEventListener("scroll", () => this.queueSpy(), { passive: true });
    new ResizeObserver(() => this.queueWire()).observe(this.frame);
    window.addEventListener("resize", () => {
      if (!this.shown) return;
      this.move(this.offset.x, this.offset.y);
      this.queueWire();
    });
    this.scrim.addEventListener("pointerdown", (event) => {
      if (event.target === this.scrim) this.close();
    });
    this.scrim.addEventListener("keydown", (event) => {
      if (!((event.ctrlKey || event.metaKey) && "+=-_0".includes(event.key))) event.stopPropagation();
      if (event.key === "Escape" || ((event.ctrlKey || event.metaKey) && event.key === ",")) {
        event.preventDefault();
        this.close();
        return;
      }
      if (event.key === "Tab") this.contain(event);
    });
    this.nav.addEventListener("keydown", (event) => {
      const tabs = this.tabs();
      const at = tabs.indexOf(document.activeElement as HTMLButtonElement);
      const go = event.key === "ArrowDown" ? at + 1 : event.key === "ArrowUp" ? at - 1 : event.key === "Home" ? 0 : event.key === "End" ? tabs.length - 1 : null;
      if (go === null || !tabs.length) return;
      event.preventDefault();
      const next = tabs[(go + tabs.length) % tabs.length];
      next.click();
      next.focus();
    });
    this.head.addEventListener("pointerdown", (event) => {
      if (event.button !== 0 || (event.target instanceof Element && event.target.closest("button"))) return;
      const from = { ...this.offset };
      const start = { x: event.clientX, y: event.clientY };
      this.head.setPointerCapture(event.pointerId);
      const move = (e: PointerEvent): void => this.move(from.x + e.clientX - start.x, from.y + e.clientY - start.y);
      const up = (): void => {
        this.head.removeEventListener("pointermove", move);
        this.head.removeEventListener("pointerup", up);
        this.head.removeEventListener("pointercancel", up);
        keep(SPOT_KEY, JSON.stringify({ settings: this.offset }));
      };
      this.head.addEventListener("pointermove", move);
      this.head.addEventListener("pointerup", up);
      this.head.addEventListener("pointercancel", up);
    });
  }

  private contain(event: KeyboardEvent): void {
    const stops = Array.from(this.frame.querySelectorAll<HTMLElement>("button, input, select, a[href]")).filter((n) => !(n as HTMLButtonElement).disabled && n.tabIndex >= 0 && n.getClientRects().length > 0);
    if (!stops.length) return;
    const at = stops.indexOf(document.activeElement as HTMLElement);
    event.preventDefault();
    stops[(at + (event.shiftKey ? -1 : 1) + stops.length) % stops.length].focus();
  }

  private move(x: number, y: number): void {
    const r = this.frame.getBoundingClientRect();
    if (!r.width) return;
    const left = r.left - this.offset.x;
    const top = r.top - this.offset.y;
    const nx = Math.min(Math.max(x, 48 - r.width - left), window.innerWidth - 48 - left);
    const ny = Math.min(Math.max(y, -top), window.innerHeight - 44 - top);
    this.offset = { x: nx, y: ny };
    this.frame.style.translate = nx || ny ? `${nx}px ${ny}px` : "";
  }

  private setRail(folded: boolean, save: boolean): void {
    this.frame.classList.toggle("is-rail-collapsed", folded);
    const words = folded ? "Expand tabs" : "Collapse tabs";
    this.fold.title = words;
    this.fold.setAttribute("aria-label", words);
    this.fold.setAttribute("aria-expanded", String(!folded));
    if (save) keep(RAIL_KEY, folded ? "1" : "0");
    this.queueWire();
  }

  private foldSection(id: string): void {
    const h = this.held.get(id);
    if (!h) return;
    const folded = h.sec.classList.toggle("is-folded");
    h.body.hidden = folded;
    h.head.setAttribute("aria-expanded", String(!folded));
    this.queueWire();
    this.queueSpy();
  }

  private mark(id: string): void {
    if (this.current === id) return;
    this.current = id;
    for (const [other, h] of this.held) {
      const on = other === id;
      h.sec.classList.toggle("is-current", on);
      h.tab.classList.toggle("is-active", on);
      h.tab.setAttribute("aria-selected", String(on));
      h.tab.tabIndex = on ? 0 : -1;
    }
    this.queueWire();
  }

  private scrollTo(id: string): void {
    const h = this.held.get(id);
    if (!h) return;
    if (h.sec.classList.contains("is-folded")) this.foldSection(id);
    const top = h.sec.getBoundingClientRect().top - this.pages.getBoundingClientRect().top + this.pages.scrollTop - 12;
    this.muted = performance.now() + 700;
    this.pages.scrollTo({ top, behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
  }

  private queueSpy(): void {
    if (this.spyRaf) return;
    this.spyRaf = requestAnimationFrame(() => {
      this.spyRaf = 0;
      if (!this.pages.clientHeight || performance.now() < this.muted) return;
      const edge = this.pages.getBoundingClientRect().top + 24;
      const list = Array.from(this.held).filter(([, h]) => !h.sec.hidden);
      const end = this.pages.scrollHeight > this.pages.clientHeight + 4 && this.pages.scrollTop + this.pages.clientHeight >= this.pages.scrollHeight - 2;
      const passed = list.filter(([, h]) => h.sec.getBoundingClientRect().top <= edge);
      const best = end ? list.at(-1) : (passed.at(-1) ?? list[0]);
      if (best) this.mark(best[0]);
    });
  }

  private queueWire(): void {
    if (this.wireRaf || !this.shown) return;
    this.wireRaf = requestAnimationFrame(() => {
      this.wireRaf = 0;
      this.draw();
    });
  }

  private draw(): void {
    const F = this.frame.getBoundingClientRect();
    const tab = this.held.get(this.current)?.tab;
    if (!this.shown || !F.width || !tab) return;
    if (tab.hidden) {
      const first = Array.from(this.held).find(([, h]) => !h.sec.hidden);
      if (first) this.mark(first[0]);
      return;
    }
    const N = this.nav.getBoundingClientRect();
    let T = tab.getBoundingClientRect();
    if (T.top < N.top || T.bottom > N.bottom) {
      this.nav.scrollTop += T.top < N.top ? T.top - N.top - 6 : T.bottom - N.bottom + 6;
      T = tab.getBoundingClientRect();
    }
    const zoom = F.width / this.frame.offsetWidth || 1;
    const at = (v: number): number => Math.round(v / zoom);
    const portY = at(this.head.getBoundingClientRect().bottom - F.top);
    const sx = at(T.right - F.left);
    const ty = at(T.top - F.top + T.height / 2);
    const rr = at(this.rail.getBoundingClientRect().right - F.left);
    const trunk = Math.round(rr - rr * 0.45);
    const dy = portY - ty;
    const r = 10;
    const dir = dy > 0 ? 1 : -1;
    const d = Math.abs(dy) < 2 * r
      ? `M ${sx} ${ty} H ${trunk} V ${portY} H -7`
      : `M ${sx} ${ty} H ${trunk - r} a ${r} ${r} 0 0 ${dir > 0 ? 1 : 0} ${r} ${dir * r} V ${portY - dir * r} a ${r} ${r} 0 0 ${dir > 0 ? 0 : 1} ${r} ${dir * r} H -7`;
    if (d !== this.wire) {
      this.wire = d;
      this.shade.setAttribute("d", d);
      this.line.setAttribute("d", d);
    }
    if (portY !== this.portY) {
      this.portY = portY;
      this.port.style.transform = `translateY(${portY}px)`;
    }
  }

  open(section?: string): void {
    if (!this.shown) {
      this.opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
      this.scrim.hidden = false;
      this.toggle.setAttribute("aria-expanded", "true");
      this.offset = { x: 0, y: 0 };
      this.frame.style.translate = "";
      const at = spot();
      if (at) this.move(at.x, at.y);
      if (!this.current) this.mark(Array.from(this.held).find(([, h]) => !h.sec.hidden)?.[0] ?? "");
      this.queueWire();
      this.held.get(this.current)?.tab.focus({ preventScroll: true });
    }
    if (section && this.held.has(section)) {
      this.mark(section);
      this.scrollTo(section);
    }
  }

  close(): void {
    if (!this.shown) return;
    this.scrim.hidden = true;
    this.toggle.setAttribute("aria-expanded", "false");
    const to = this.opener;
    this.opener = null;
    if (to?.isConnected) to.focus();
  }
}
