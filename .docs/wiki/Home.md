# FormMCP

FormMCP is one MCP server for the whole Form family. Add it once to Claude Code, Codex, Cursor, Antigravity or Grok Build, and the agent sees every Form app in one short list, with a line on what each is for and whether it has an MCP server, whether or not any app is installed. An app's own tools load only when a task needs them (`app_tools`, `call_app`), and their results pass through unchanged. FormMCP suggests and FormPortal installs: FormMCP never installs anything. A Rust engine (`formmcp-core`) does all the work; the command line, the MCP server over stdio or local HTTP, a Tauri 2 window, and an Android app all call it. The window chooses which apps and tools each agent gets, keeps secrets in the system keychain, runs hooks and tracing, shows the activity, and starts agent programs from its dock.

**Current version:** v0.18.0 · **Stack:** Rust (`formmcp-core`, `formmcp-cli`), Tauri 2 shell, vanilla TypeScript and Vite window with no runtime dependencies, Kotlin (Android shell) · **Platforms:** macOS, Windows, Linux, web (the window in a browser shows the family list only), Android (in testing)

## Status at a glance

| Area | State |
| --- | --- |
| The family list, `family_apps`, `suggest_app`, the signed catalogue | Stable, released |
| Gateway to apps' own tools, resources and prompts | Stable, released |
| Apps per agent, single tools, profiles, start policies | Stable, released |
| Secrets, the file check, hooks, tracing, the activity log | Stable, released |
| Connecting Claude Code, Codex, Cursor, Antigravity, Grok Build | Stable; Antigravity's session name has not been seen yet, so its sessions may count as other agents ([[Agents-and-MCP]]) |
| Agent dock, providers, the Assistant, own titlebar (v0.17.0) | Released, new |
| Extensions (Form Extension Contract, API 1) | Working ([[Extensions]]) |
| Desktop apps for macOS, Windows and Linux | Released by formcompiler |
| Android (Android 14 or later, arm64) | **In testing.** v0.17.0's APK failed to build; v0.17.1's builds and the release index lists `formmcp-0.17.1-android-arm64.apk`, but it has not been run on a device. On Android, other Form apps' engines are found but **not yet called**; app secrets, hooks, tracing, profile import and export, the file check and extensions are desktop only ([[Android]]) |
| Saving on Android through ACTION_CREATE_DOCUMENT | **Not built.** FormMCP for Android saves no files; profile export, the one save the desktop has, says "Not available on Android" |
| Updates | FormMCP does not update itself; FormPortal does |

## Where to go

| Page | What it covers |
| --- | --- |
| [[User-Manual]] | The user manual: the window, every menu, panel and switch, for people using FormMCP |
| [[Manual-Apps-and-Tools]] | The app list, Apps for, On for, single tools, Always show tools, start policies |
| [[Manual-Connecting-Agents]] | The agent cards, HTTP, Copy setup, New token |
| [[Manual-Profiles-and-Safety]] | Profiles, secrets, hiding secrets, the file check, hooks, tracing, the activity log |
| [[Manual-Agent-Dock-and-Assistant]] | The Agents panel, starting agent programs, providers, the Assistant |
| [[Manual-Extensions-and-Demos]] | Extensions and the three demos |
| [[Manual-Settings-and-Keys]] | Settings, themes, interface size, the titlebar, the menus and shortcuts |
| [[Manual-Android-and-Touch]] | FormMCP on Android |
| [[Getting-Started]] | Install, run from source, build, the desktop download, the APK, ports, variables |
| [[Architecture]] | The engine, the family list, the gateway, safety, the shell, the window, how a call flows |
| [[Agents-and-MCP]] | The tools, connecting each agent, per-agent switches, profiles, HTTP, secrets, hooks, tracing, the dock |
| [[Extensions]] | FormMCP as a host of the Form Extension Contract |
| [[Window]] | The frontend: one command list, menus, the titlebar, panels, zero-flash rules |
| [[Desktop-Shell]] | The Tauri shell and headless `formmcp mcp` |
| [[Android]] | The Android app, how the APK is built, what works and what does not |
| [[Development-Workflow]] | Conventions, the CI checks, branches and pull requests |
| [[Releasing]] | formcompiler, the version sites, the CHANGELOG, the merge-commit flow |
| [[Troubleshooting]] | Known failure modes and their fixes |

## Editing this wiki

The source of truth is `.docs/wiki/` in this repository. Edit pages there on a `docs/*` branch and merge them through a pull request like any other change. The `wiki` workflow (`.github/workflows/wiki.yml`) publishes the folder to the GitHub wiki on every push to main that touches `.docs/wiki/`, and can be run by hand. Direct edits in the GitHub wiki UI are overwritten at the next publish, so keep changes in the repository. The GitHub wiki must have one page created by hand once before the first publish; until then the workflow stops and says so.

Changing a subsystem's contract means updating its page in the same pull request. `BUILD_NOTES.md` and the `HASHOUT_LOG.md` files hold the reasons behind each version.

Formatting rules for every page: no emoji anywhere, no em dash (use an interpunct `·`, a comma, a colon or parentheses), versions written `v1.2.3` with dots, times in US Eastern.
