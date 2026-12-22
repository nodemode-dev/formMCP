import { commands, enabled, register, run, toolName } from "./commands";
import { showPage } from "./home";
import { engineCall, type Invoke } from "./platform";

type ProviderRow = { id: string; kind: "preset" | "custom"; name: string; base_url: string; model: string; key_ref: string; key: boolean | null; editable_url: boolean };
type ProviderState = { active: string; list: ProviderRow[]; assistant: { enabled: boolean } };
type Model = { id: string; name: string; anthropic: boolean };
type Message = { role: "user" | "assistant" | "tool"; content: string; tool_calls?: { id: string; function: { name: string; arguments: string } }[]; tool_call_id?: string };

const ROUNDS = 6;

function find<T extends HTMLElement>(id: string): T {
  return document.getElementById(id) as T;
}

function setText(node: Element | null, text: string): void {
  if (node && node.textContent !== text) node.textContent = text;
}

export function mountProviders(invoke: Invoke | undefined, say: (text: string) => void): void {
  const pick = find<HTMLSelectElement>("provider-pick");
  const url = find<HTMLInputElement>("provider-url");
  const model = find<HTMLInputElement>("provider-model");
  const models = find<HTMLDataListElement>("provider-models");
  const load = find<HTMLButtonElement>("provider-load");
  const form = find<HTMLFormElement>("provider-form");
  const save = find<HTMLButtonElement>("provider-save");
  const keyForm = find<HTMLFormElement>("provider-key-form");
  const key = find<HTMLInputElement>("provider-key");
  const keySave = find<HTMLButtonElement>("provider-key-save");
  const keyRemove = find<HTMLButtonElement>("provider-key-remove");
  const keyState = find<HTMLElement>("provider-key-state");
  const customForm = find<HTMLFormElement>("custom-form");
  const customName = find<HTMLInputElement>("custom-name");
  const customUrl = find<HTMLInputElement>("custom-url");
  const customModel = find<HTMLInputElement>("custom-model");
  const customKey = find<HTMLInputElement>("custom-key");
  const customAdd = find<HTMLButtonElement>("custom-add");
  const customRemove = find<HTMLButtonElement>("custom-remove");
  const assistantSwitch = find<HTMLButtonElement>("assistant-switch");
  const assistantToggle = find<HTMLButtonElement>("assistant-toggle");
  const panel = find<HTMLElement>("assistant");
  const log = find<HTMLOListElement>("assistant-log");
  const ask = find<HTMLFormElement>("assistant-form");
  const input = find<HTMLInputElement>("assistant-input");
  const send = find<HTMLButtonElement>("assistant-send");
  if (!pick || !panel) return;

  let state: ProviderState | null = null;
  let anthropic = new Map<string, boolean>();
  let history: Message[] = [];
  const call = (cmd: string, args: Record<string, unknown> = {}): Promise<unknown> => engineCall(invoke, cmd, args);
  const current = (): ProviderRow | undefined => state?.list.find((p) => p.id === pick.value);

  const showRow = (): void => {
    const p = current();
    if (!p) return;
    if (document.activeElement !== url) url.value = p.base_url;
    url.readOnly = !p.editable_url;
    if (document.activeElement !== model) model.value = p.model;
    setText(keyState, p.key === null ? "No key needed" : p.key ? "Key kept" : "No key yet");
    keyRemove.disabled = !p.key;
    customRemove.hidden = p.kind !== "custom";
    save.disabled = false;
  };

  const show = (s: ProviderState): void => {
    state = s;
    const wanted = new Set(s.list.map((p) => p.id));
    for (const o of Array.from(pick.options)) if (!wanted.has(o.value)) o.remove();
    s.list.forEach((p, i) => {
      let o = Array.from(pick.options).find((x) => x.value === p.id);
      if (!o) {
        o = document.createElement("option");
        o.value = p.id;
        pick.add(o, i);
      }
      setText(o, p.kind === "custom" ? `${p.name} (custom)` : p.name);
    });
    if (pick.value !== s.active) pick.value = s.active;
    pick.disabled = false;
    load.disabled = false;
    assistantSwitch.disabled = false;
    assistantSwitch.setAttribute("aria-checked", String(s.assistant.enabled));
    assistantToggle.hidden = !s.assistant.enabled;
    const narrow = document.querySelector<HTMLElement>('.home-narrow [data-go="assistant"]');
    if (narrow) narrow.hidden = !s.assistant.enabled;
    if (!s.assistant.enabled && !panel.hidden) {
      showPage("start");
      panel.hidden = true;
      assistantToggle.setAttribute("aria-expanded", "false");
    }
    showRow();
    register([{ id: "agents.assistant", label: "Assistant", menu: "Agents", separatorBefore: true, order: 12, assistant: false, enabled: () => state?.assistant.enabled === true, run: () => togglePanel() }]);
  };

  const act = async (cmd: string, args: Record<string, unknown>, done: string): Promise<boolean> => {
    try {
      show((await call(cmd, args)) as ProviderState);
      if (done) say(done);
      return true;
    } catch (e) {
      say(`Could not change the provider: ${String((e as Error).message ?? e)}`);
      return false;
    }
  };

  const togglePanel = (): void => {
    if (showPage("assistant")) {
      input.focus({ preventScroll: true });
      return;
    }
    const opening = panel.hidden;
    panel.hidden = !opening;
    assistantToggle.setAttribute("aria-expanded", String(opening));
    if (opening) input.focus({ preventScroll: true });
  };

  const line = (who: string, text: string, fail = false): void => {
    const li = document.createElement("li");
    li.className = `assistant-row${fail ? " is-fail" : ""}`;
    const name = document.createElement("span");
    name.className = "assistant-who";
    name.textContent = who;
    const body = document.createElement("span");
    body.className = "assistant-text";
    body.textContent = text;
    li.append(name, body);
    log.append(li);
    li.scrollIntoView({ block: "nearest" });
  };

  const tools = (): Record<string, unknown>[] =>
    commands
      .filter((c) => c.assistant !== false && enabled(c))
      .map((c) => ({ name: toolName(c.id), description: `${c.label} (${c.menu} menu)`, parameters: { type: "object", properties: {} } }));

  const converse = async (text: string): Promise<void> => {
    history.push({ role: "user", content: text });
    const p = current();
    const flag = anthropic.get(p?.model ?? "") ?? false;
    for (let round = 0; round < ROUNDS; round += 1) {
      const reply = (await call("assistant_send", { messages: history, tools: tools(), anthropic: flag })) as Message;
      history.push(reply);
      if (reply.content) line("Assistant", reply.content);
      const asked = reply.tool_calls ?? [];
      if (!asked.length) return;
      for (const t of asked) {
        const c = commands.find((x) => toolName(x.id) === t.function.name && x.assistant !== false);
        const ran = c ? await run(c.id) : false;
        line("Ran", c ? `${c.menu}: ${c.label}${ran ? "" : " (not available now)"}` : t.function.name, !ran);
        history.push({ role: "tool", tool_call_id: t.id, content: ran ? "done" : "not available now" });
      }
    }
    line("Assistant", "Stopped after six steps; ask again to go on.");
  };

  if (!invoke) {
    for (const node of [pick, url, model, load, save, key, keySave, keyRemove, customAdd, assistantSwitch]) node.disabled = true;
    setText(keyState, "Open the FormMCP app to choose a provider");
    return;
  }

  pick.addEventListener("change", () => void act("provider_use", { id: pick.value }, `${current()?.name ?? pick.value} is the provider from now on.`));
  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const p = current();
    if (!p) return;
    save.disabled = true;
    void act("provider_save", { provider: { id: p.id, name: p.name, base_url: url.value, model: model.value } }, `Saved ${p.name}${model.value.trim() ? ` with ${model.value.trim()}` : ""}.`);
  });
  load.addEventListener("click", async () => {
    const p = current();
    if (!p) return;
    load.disabled = true;
    try {
      const found = (await call("provider_models", { id: p.id })) as { models: Model[] };
      anthropic = new Map(found.models.map((m) => [m.id, m.anthropic]));
      models.replaceChildren(...found.models.map((m) => {
        const o = document.createElement("option");
        o.value = m.id;
        if (m.name !== m.id) o.label = m.name;
        return o;
      }));
      say(`${p.name} offers ${found.models.length} models; type or pick one in Model.`);
    } catch (e) {
      say(`Could not read ${p.name}'s models: ${String((e as Error).message ?? e)}`);
    } finally {
      load.disabled = false;
    }
  });
  keyForm.addEventListener("submit", (e) => {
    e.preventDefault();
    const p = current();
    if (!p || !key.value.trim()) return;
    const value = key.value;
    key.value = "";
    void act("provider_key", { id: p.id, value }, `Kept the key for ${p.name}. It is sent only to ${p.base_url}.`);
  });
  keyRemove.addEventListener("click", () => {
    const p = current();
    if (p) void act("provider_key", { id: p.id, value: null }, `Removed the key for ${p.name}.`);
  });
  customForm.addEventListener("submit", async (e) => {
    e.preventDefault();
    customAdd.disabled = true;
    const ok = await act("provider_save", { provider: { name: customName.value, base_url: customUrl.value, model: customModel.value } }, "");
    if (ok && state) {
      const made = [...state.list].reverse().find((p) => p.kind === "custom" && p.name === customName.value.trim());
      if (made) {
        await act("provider_use", { id: made.id }, "");
        if (customKey.value) await act("provider_key", { id: made.id, value: customKey.value }, "");
        say(`Added ${made.name} and chose it.`);
      }
      customName.value = customUrl.value = customModel.value = customKey.value = "";
    }
    customAdd.disabled = false;
  });
  customRemove.addEventListener("click", () => {
    const p = current();
    if (p?.kind === "custom") void act("provider_remove", { id: p.id }, `Removed ${p.name} and its key.`);
  });
  assistantSwitch.addEventListener("click", () => {
    const on = assistantSwitch.getAttribute("aria-checked") !== "true";
    assistantSwitch.disabled = true;
    void act("assistant_set", { on }, on ? "The assistant is on: Assistant opens it. It acts only through FormMCP's own menu commands." : "The assistant is off.");
  });
  assistantToggle.addEventListener("click", togglePanel);
  ask.addEventListener("submit", (e) => {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    input.value = "";
    send.disabled = true;
    line("You", text);
    void converse(text)
      .catch((err) => line("Assistant", String((err as Error).message ?? err), true))
      .finally(() => {
        send.disabled = false;
      });
  });
  find<HTMLButtonElement>("assistant-clear").addEventListener("click", () => {
    history = [];
    log.replaceChildren();
  });
  void call("providers").then((s) => show(s as ProviderState)).catch((e) => setText(keyState, `Providers could not be read: ${String((e as Error).message ?? e)}`));
}
