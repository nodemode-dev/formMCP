---
name: formmcp-harness
description: Find the Form family app that fits a task through formMCP, and drive it through its own tools when it is reachable. Use when the person wants something a Form app does (edit a picture, cut a video, mix audio, lay out a page, draw vector art, take notes, make slides, encode media, manage a library) and formmcp tools are available, or formMCP or the Form family is mentioned. Not for installing apps (FormPortal does that) and not for changing formMCP's own code (read CLAUDE.md).
---

# formMCP harness

formMCP is one MCP server for the whole Form family. It keeps the conversation small: an app costs one line until it is needed, and an app's own tools are loaded only for the app the task needs.

## The tools

| Tool | Changes anything | What it does |
| --- | --- | --- |
| `family_apps` | no | every Form app: `id`, `name`, `kind`, a one-line `summary`, `mcp` (it has an MCP server), `state` (`live`, `public`, `prelaunch`), `installed` (by FormPortal on this computer) and `reach` (`dev`, `formportal`, or null: how formMCP can start its server here); `mcp_only: true` keeps the apps with a server |
| `suggest_app` | no | the person's `task` in their words in, up to five apps out (best first), each with `installed`, `reach` and `next`: call `app_tools`, install it with FormPortal, install FormPortal first, or why an agent cannot drive it yet |
| `app_tools` | no | starts one app's own server (or reuses it) and returns its tools with input schemas, its name and version, and its instructions; `refresh: true` asks again |
| `call_app` | what the app's tool changes | runs one of that app's tools with `arguments` and returns the app's own result unchanged |
| `app_resources` | no | the resources one app offers (each with a `uri`) and its resource templates; empty with a note when it offers none |
| `read_app_resource` | no | one resource's contents by its `uri`, as the app sent them |
| `app_prompts` | no | the prompt templates one app offers, with their arguments |
| `get_app_prompt` | no | one prompt filled with its `arguments` (strings): the app's messages, ready to follow |
| `extensions_list` | no | the extensions installed in formMCP itself: `state`, permissions and `commands` (see below) |
| `extension_command` | what the extension's command changes in formMCP's settings | runs one extension command (`id`, `command`, `args`) in formMCP's window, which must be open |
| `demo_open` | no | opens one of formMCP's demos (`window`, `connect` or `safety`) beside formMCP's window, which must be open |

## Workflow

1. Call `suggest_app` with the task in the person's words, and follow the first suggestion's `next` unless a later one clearly fits better. Use `family_apps` (once per conversation) when the person wants the whole family or `suggest_app` finds nothing. If two apps fit, name both and say how they differ.
2. If the app has `reach`, call `app_tools` for that one app, read its instructions and the tool you need, then `call_app`. Load another app only when the task moves to it.
3. Before a `call_app` that changes the person's files or computer (the app's tool is not read-only, or says so), say what will change and get their go-ahead. The app's own tool descriptions and annotations decide this, not formMCP's. The app then asks the person itself as well (step 11), so say that an answer is coming in the app's window.
4. If the app has no `reach`: when `installed` is false, say which app fits and that FormPortal (`id` `formai`) installs and updates the Form apps; formMCP never installs. When `installed` is true but `reach` is null, FormPortal could not be found to start it, or the app's install names no launcher yet; say so plainly.
5. When `app_tools` or `call_app` fails, the message carries the app's own last output. Pass on what it asks for (for example form.md asks for `FORMMD_MCP_TOKEN`, a personal API token from its Account settings, which the person keeps in formMCP's Safety panel or with `formmcp cli secret set formmd FORMMD_MCP_TOKEN`; never ask them to paste it into the chat) instead of retrying.

6. An app missing from `family_apps`, or refused as "turned off" for this agent, and a tool missing from `app_tools` (listed in `hidden`) or refused in `call_app`, were turned off by the person in formMCP's window, directly or through a profile the message names. Say so and suggest they turn it on there; do not look for a way around it. A refusal that comes from the app itself is a different case: see step 11.
7. When `app_tools` shows `offers.resources` or `offers.prompts`, the app's own documents and prompt templates are reachable through `app_resources` and `read_app_resource`, `app_prompts` and `get_app_prompt`; read what the task needs rather than everything.
8. Tools named `[id]__[tool]` (for example `formai__status`) are an app's own tools that the person chose to always show; they behave as `call_app` with that app.
9. `source` in `family_apps` says whether the list is the signed family catalogue or the bundled list, and why; mention it only when it matters (a newer app the person names is missing, for example).
10. "[redacted by formMCP]" in a result stands for a secret or token formMCP hid; work without it. A call refused by "formMCP's before-call hook", or an app "not started" because its installed files changed, was stopped by a rule the person set or by formMCP's check: tell them the reason as given and do not retry around it.
11. The app behind `call_app` can refuse too. Every Form app asks the person in its own window before an outside agent changes anything, and to the app formMCP is an outside agent, so a `call_app` that changes something can be refused, or can wait for an answer, even though formMCP let it through. The message is the app's own: pass it on and do not retry in a loop or look for a way around it. Tell the person what to do: open the app and answer its question, or, if they want agents to go ahead without asking, set that app's Outside agents choice (Ask, Allowed or Blocked) in the app's own settings, where its message says. Only the app's window can change that choice, not formMCP and not you. Under Blocked the app refuses every time. Once the person has answered or changed it, call again once.

## formMCP's own extensions

`extensions_list` and `extension_command` are about extensions installed in formMCP itself (by FormPortal, or from a folder by form.ext), not about the other apps. `extensions_list` gives each one's `state` (`ready`, or `refused` with the `reason`), its permissions and its `commands`; `extension_command` (`id`, `command`, `args`) runs one in the formMCP window. The window must be open ("open FormMCP and ask again" otherwise), and the first run of a version asks the person there to allow it; a refusal fails the call, so do not retry it. A command can change formMCP's settings (apps and tools on or off, start policies, profiles): say so and get the go-ahead first. Without MCP: `./formmcp cli extensions` and `./formmcp cli extension [id] [command] [args JSON]`.

## formMCP's demos

When the person wants to see what formMCP does, `demo_open` (`id`: `window`, `connect` or `safety`) opens one of its three demos in a window of its own beside formMCP's window, which must be open. `window` shows every Form app, the per-agent switches and the Lab (suggest, console, redact, three replayed flows); `connect` shows the config written for Claude Code, Codex and Cursor, HTTP with its token and refusals, and what each agent sees; `safety` replays a recorded session against the Safety settings, hooks, tracing and the file check. A demo is a sandboxed copy in a prepared state with no access to formMCP's commands, so it changes nothing; it needs no go-ahead. In the window they are under the Demos button, and on macOS in the Help menu.

## formMCP itself, Android, FormPortal's folder

- formMCP is in its own list (`id` `formmcp`). Its tools are the ones already in this connection: never `app_tools` or `call_app` it; it answers that it is this server.
- `family_apps` adds `android: true` or `false` for an app when the family spec says whether it has an Android build. `./formmcp cli app [id]` prints everything the spec says under `suite`: Android, MCP command and transport, skills path, providers, assistant, dock agents per platform, menus, FormSlot.
- On Android, formMCP serves agents in Termux over local HTTP (the person turns HTTP on in its window and copies the setup). There it does not reach other Form apps' engines yet: `family_apps` and `suggest_app` work, and `formslot` is reachable with `reach` `bundled`. Say so plainly when an app cannot be reached on the device.
- An app FormPortal installed in a folder the person chose (FormPortal's Preferences, Apps) is found and checked there. If an app is "not started" because its install is outside FormPortal's apps folder, the message names the folder formMCP checked; pass it on.
- formMCP's window has an optional assistant that runs formMCP's own menu commands through a language model the person chose in Settings. It is not an agent you talk to; leave it to the person.

## Without MCP

`./formmcp cli apps` (and `--mcp-only`) prints the list as JSON; `./formmcp cli app [id]` one app; `./formmcp cli reach` how each app would be started here; `./formmcp cli suggest [task]` the suggestions; `./formmcp cli catalog` where the list comes from; `./formmcp cli expose [id] on|off` always show an app's tools; `./formmcp cli for [agent] [id] on|off` and `tool [id] [tool] on|off` turn an app off for one agent or one tool off for all; `./formmcp cli agents install` adds formMCP to Claude Code, Codex, Cursor, Antigravity and Grok for the user account; `./formmcp cli serve` serves the same tools over HTTP on this computer (`http token` gives the access token).
