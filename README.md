<p align="center"><img src="assets/app-icon/formMCP-256.png" width="128" height="128" alt="FormMCP icon: a folded orange and violet ribbon shaped like the letters M and C on a dark tile"></p>

<h1 align="center">FormMCP</h1>

<p align="center">
  <b>Agent gateway; one MCP connection from Claude Code, Codex, Cursor, Antigravity and Grok to the Form family.</b><br>
  Every Form app in one short list, an app's own tools loaded only when a task needs them,<br>
  and it never installs anything. Local, and yours.
</p>

<p align="center">
  <img alt="Status: Live - v0.18.2" src="https://img.shields.io/badge/status-Live%20--%20v0.18.2-2ea043?style=flat-square">
  <img alt="version 0.18.2" src="https://img.shields.io/badge/version-0.18.2-eef0f4?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-B7410E?style=flat-square&logo=rust&logoColor=white">
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square">
  <img alt="macOS, Windows, Linux" src="https://img.shields.io/badge/macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-native-2f7bf5?style=flat-square">
  <img alt="License: GPL-3.0" src="https://img.shields.io/badge/license-GPL--3.0-3a3a3a?style=flat-square">
</p>

<p align="center">
  <a href="https://formmcp.formai.tools/"><b>Download FormMCP on formai.tools</b></a> ·
  <a href="#run-it-from-source">Run it from source</a>
</p>

<br>

<p align="center">
  <img src="docs/images/formmcp-hero.png" alt="The FormMCP window in the browser demo: Claude Code, Codex, Cursor and Antigravity connected, an HTTP bar, cards for the Form apps with per-agent switches, and an Activity log of sessions and family_apps and suggest_app calls" width="100%">
  <br><sub>The window, as the offline browser demo shows it: the Form family as agents see it, with a live log of the sessions and calls from four agents.</sub>
</p>

<p align="center">
  <a href="#features">Features</a> · <a href="#everything-in-the-box">In the box</a> · <a href="#built-for-agents">Agents</a> · <a href="#under-the-hood">Under the hood</a> · <a href="#download">Download</a> · <a href="#run-it-from-source">Run from source</a>
</p>

<br>

<table>
  <tr>
    <td width="25%" valign="top"><h3>Cheap on context</h3>One line per app and no app's tools, so the family list stays small instead of loading every app's tools up front.</td>
    <td width="25%" valign="top"><h3>You choose what each agent gets</h3>Turn an app or a single tool off for Claude Code, Codex, Cursor, Antigravity or Grok, and share the setup as a named profile.</td>
    <td width="25%" valign="top"><h3>Safe by default</h3>Secrets live in the system keychain (or an encrypted file where there is none), results are scrubbed, and an installed app whose files changed is refused.</td>
    <td width="25%" valign="top"><h3>Agent-ready</h3>The same engine runs the window, a command line and an MCP server over stdio or local HTTP.</td>
  </tr>
</table>

<br>

## Features

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/formmcp-agents.webp" alt="The FormMCP window with Codex selected and one app switched off for Codex" width="100%">
      <br><sub>Apps per agent: one app is turned off for Codex only.</sub>
      <h3>Per-agent control</h3>
      Off apps leave that agent's lists and are refused with the reason. Changes apply from the next request.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/formmcp-safety.png" alt="The Safety panel with keychain secrets, hide-secrets and file-check switches, before and after hooks and a tracing field" width="100%">
      <br><sub>The Safety panel: secrets, hooks and tracing.</sub>
      <h3>Safety you can see</h3>
      Hooks can allow or refuse each call, and tracing sends names and outcomes, never arguments, to an OpenTelemetry collector.
    </td>
  </tr>
</table>

## Everything in the box

<table>
  <tr>
    <td width="33%" valign="top"><h4>11 MCP tools</h4>family_apps · suggest_app · app_tools · call_app · app_resources · read_app_resource · app_prompts · get_app_prompt · extensions_list · extension_command · demo_open</td>
    <td width="33%" valign="top"><h4>Controls</h4>Apps per agent · single tools · profiles · start policies · hooks · secrets · tracing · activity log · 26 themes · interface size</td>
    <td width="33%" valign="top"><h4>Transports</h4>stdio · local HTTP at <code>127.0.0.1:5625/mcp</code> with an access token · Claude Code, Codex, Cursor, Antigravity and Grok</td>
  </tr>
</table>

## Built for agents

FormMCP suggests; FormPortal installs. The agent sees one short list and loads one app's own tools on demand.

```sh
./formmcp cli apps                        # the family list as JSON
./formmcp cli reach                       # how each app's server would be started on this computer
./formmcp cli agents install              # add FormMCP to Claude Code, Codex, Cursor, Antigravity and Grok
./formmcp cli doctor                      # start each installed app's server, count its tools, and say why one fails
./formmcp run mcp                         # MCP server on stdio for Claude Code, Codex, Cursor, Antigravity and Grok (--check: version and tool count)
```

`.mcp.json` (read by Claude Code and Grok), `.codex/config.toml` and `.cursor/mcp.json` are already wired in this repo. See [`AGENTS.md`](AGENTS.md).

## Agents, providers and menus

- **Home:** the window opens on Start: connect an agent, the Form apps on this computer, and what needs attention. A side panel you can resize or hide leads to Apps, Clients, Profiles, Safety, Activity, Extensions, Demos and Agents.
- **Agent dock:** Agents in the side panel, and the Agents menu, list Claude Code, Codex, OpenCode, Grok Build, Cursor, Antigravity, Ollama and the language model providers. What is installed starts in a new terminal; what is missing sits under Not found with its install line. Open Terminal and Agent Activity and Setup are there too.
- **Providers:** Preferences, Provider picks OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama or LM Studio, or a custom OpenAI-compatible address, with the model typed or picked from the provider's list. Keys stay in the system keychain and go only to that provider's address.
- **Assistant:** an optional panel, off until Preferences turns it on, that runs FormMCP's own menu commands for you through the chosen model.
- **Menus:** on Linux and Windows FormMCP draws one titlebar with its menu bar (File, Edit, View, Agents, Window, Help), the title and its window buttons; on Linux, Preferences can use the desktop's titlebar instead, with the menus in a row under it. On macOS the menus are only in the menu bar at the top of the screen.
- **FormPortal's apps folder:** apps installed into a folder chosen in FormPortal (Preferences, Apps) are found and checked there.

## Android

FormMCP runs on Android 14 and newer (64-bit Arm): tablets, Samsung DeX, Chromebooks and phones. Its engine is the same Rust engine, and it serves agents that run on the device in Termux over local HTTP, in a foreground service with its notification while it is on. The Agents panel lists and starts the agents Termux reports (Claude Code, Codex, OpenCode, Grok Build) once Termux allows it, reaches Ollama by its address, and the providers and assistant work as on a computer. FormSlot is bundled as its own program. On Android FormMCP finds the other Form apps' running engines (when they are signed with the same key) but does not call them yet, and the desktop's agent cards, app secrets, hooks and tracing are not there; [`android/README.md`](android/README.md) lists what differs and how to build the APK (`setup/build_android`).

## Extensions

FormMCP loads extensions made to the Form Extension Contract (API 1): FormPortal installs them, form.ext runs one from a folder. The Extensions page lists them, runs their commands and reloads the list; each extension runs in a sandboxed frame, asks once per version for what it needs, and changes FormMCP's settings only through the window's own commands, as one step you can undo. Agents reach them with `extensions_list` and `extension_command` (`./formmcp cli extensions`). What an extension can read and change is in [`docs/EXTENSIONS.md`](docs/EXTENSIONS.md).

## Under the hood

- **Headless first:** the engine and the MCP server need no window, and the installed app answers `formmcp mcp` without opening one.
- **Family list:** the signed family catalogue over a list generated from the family spec, and every answer says which was used.
- **Pass-through:** `call_app` returns an app's own result unchanged, so the tools are always the running app's.
- **Window:** vanilla TypeScript and Vite with zero runtime dependencies, painted complete in its first frame.
- **Local only:** HTTP binds 127.0.0.1, checks Host and Origin, and needs a token on every request.
- **Tested:** 75 Rust tests (family list and its generator, catalogue keys, reach, the MCP server over stdio and HTTP, the agents' files, finding Claude Code).

<!-- formbench:start -->
## FormBench

<p>
  <a href="https://formai.tools/benchmarks/formmcp/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://formai.tools/benchmarks/formmcp/score-dark.svg">
      <img src="https://formai.tools/benchmarks/formmcp/score.svg" alt="FormMCP's current FormBench scores: Parity and Beyond" width="720">
    </picture>
  </a>
</p>

How FormMCP compares with what it replaces and with its open rivals, check by check: [formai.tools/benchmarks/formmcp](https://formai.tools/benchmarks/formmcp/). The picture always shows the newest scores.
<!-- formbench:end -->

## Download

| Platform | Download | Release |
|---|---|---|
| macOS | [Download FormMCP for macOS](https://formai.tools/get/formmcp/macos) | [FormMCP releases on FormCompiler](https://github.com/nodemode-dev/formcompiler/releases?q=formMCP-v&expanded=true) |
| Windows | [Download FormMCP for Windows](https://formai.tools/get/formmcp/windows) | [FormMCP releases on FormCompiler](https://github.com/nodemode-dev/formcompiler/releases?q=formMCP-v&expanded=true) |
| Linux | [Download FormMCP for Linux](https://formai.tools/get/formmcp/linux) | [FormMCP releases on FormCompiler](https://github.com/nodemode-dev/formcompiler/releases?q=formMCP-v&expanded=true) |
| Android | `formmcp-<version>-android-arm64.apk` | [FormMCP releases on FormCompiler](https://github.com/nodemode-dev/formcompiler/releases?q=formMCP-v&expanded=true) |

All FormMCP builds are compiled and released from [FormCompiler](https://github.com/nodemode-dev/formcompiler); this repo holds the source.

**Updates come through FormPortal.** FormMCP does not update itself: install [FormPortal](https://formai.tools/formportal/) and it keeps FormMCP up to date, or download the new version from the links above.

## Demo

Three demos open in a browser by double-click, with no server or install, and each runs the real FormMCP window on the real family list. Nothing is installed or sent anywhere, and they link to each other.

The app opens the same three demos itself: Demos in the side panel lists them, and on macOS the Help menu has one item per demo. Each opens in its own window, a sandboxed FormMCP in a prepared state that has no access to the app's commands, so it never changes your settings, your agents' files, the keychain or any app; close the window to leave. Agents can open one with the MCP tool `demo_open` (`window`, `connect` or `safety`) while FormMCP's window is open.

- [`demo/index.html`](demo/index.html), demo 1: rank apps for a task with `suggest_app`, run the MCP tools in a console, hide secrets in results, and save, import and export profiles. See [`demo/README.md`](demo/README.md).
- [`demos/connect/index.html`](demos/connect/index.html), demo 2, connecting agents: the config FormMCP writes for Claude Code, Codex, Cursor, Antigravity and Grok, HTTP mode with its token and refusals, and what each agent sees under a profile. See [`demos/connect/README.md`](demos/connect/README.md).
- [`demos/safety/index.html`](demos/safety/index.html), demo 3, safety and activity: secret hiding, hooks, tracing and the file check on a replayable log of agent calls. See [`demos/safety/README.md`](demos/safety/README.md).

## Run it from source

Prefer it in your browser, or want to contribute? Run the web UI straight from this repo.

**Requires:** Rust stable, Node 20.19 or newer. On Linux, `libdbus-1-dev` and `pkg-config` for the keychain, and WebKitGTK 4.1 for the window.

```sh
git clone git@github.com:nodemode-dev/formMCP.git
cd formMCP
./formmcp_oc_install   # checks the tools and installs the window's packages
./formmcp              # the window at http://localhost:5620
```

On Windows run `formmcp_oc_install.bat`, then `formmcp.bat`. Form app checkouts in the folder beside this one are found on their own.

| Service | URL | Notes |
|---|---|---|
| Window (Vite) | http://localhost:5620 | localhost only; preview is on 5621 |
| MCP over HTTP | http://127.0.0.1:5625/mcp | while the window or `formmcp serve` runs; `FORMMCP_HTTP_PORT` changes it |

| Variable | Purpose |
|---|---|
| `FORMMCP_DEV_ROOTS` | Folders holding Form app checkouts (empty turns the search off) |
| `FORMMCP_CATALOG` | Catalogue address to read instead of the public store |
| `FORMMCP_HOME` | Where settings, the activity log and the access token are kept |

> [!IMPORTANT]
> **Status:** live. FormMCP is built and released for macOS, Windows and Linux. In a plain browser the window shows the family list only; its live panels need the desktop shell. See [`.docs/wiki/Architecture.md`](.docs/wiki/Architecture.md).

**Contributing:** branch from `main`, keep changes to source here, and leave packaging and releases to formcompiler. See [`.docs/BRANCHING.md`](.docs/BRANCHING.md) and [`AGENTS.md`](AGENTS.md).

## Repository

| Path | What it is |
|---|---|
| `core/` | the engine: family list, reach, running apps, the MCP server and the safety parts |
| `cli/` | `formmcp-cli`, the command line and MCP server |
| `src-tauri/` | the Tauri 2 shell: the window, and `formmcp mcp` with no window |
| `frontend/` | the window: tokens, layers, one list |
| `setup/` | `family.py`, which generates the family list from the family spec |

Docs: [`.docs/wiki`](.docs/wiki) · Agents: [`CLAUDE.md`](CLAUDE.md), [`AGENTS.md`](AGENTS.md)

---

## Maintainers

| Maintainer | Role |
|---|---|
| [@nodemode-ai](https://github.com/nodemode-ai) | Owner |
| [@gbarnai](https://github.com/gbarnai) | Co-owner |

Code owners are set in [`.github/CODEOWNERS`](.github/CODEOWNERS).

## License

FormMCP is licensed under the GNU General Public License v3.0 ([`LICENSE`](LICENSE), SPDX `GPL-3.0-only`). Copyright 2026 NodeAgentc, Inc. Third-party notices: [`NOTICE.md`](NOTICE.md).

<sub>Claude Code is a product of Anthropic, Codex of OpenAI, Cursor of Anysphere, Antigravity of Google and Grok of xAI; they are named only as the agent clients FormMCP connects to. FormMCP is not affiliated with or endorsed by them.</sub>
