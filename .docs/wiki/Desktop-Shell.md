# Desktop Shell

The desktop app is a Tauri 2 shell in `src-tauri/` around the window in `frontend/`. It adds nothing to the engine: every command it answers calls `formmcp-core`. Its one special trick is that the installed program is also its own MCP launcher: when its first argument is `mcp`, it serves MCP on stdio before any window code runs, so `formmcp mcp` works with no window and no separate command-line install.

## Layout

| Path | What lives there |
| --- | --- |
| `src-tauri/src/main.rs` | calls `formmcp_shell::run()` |
| `src-tauri/src/lib.rs` | `run`: the `mcp` short-cut, the main window, the HTTP server while the window is open, and every command the page calls (`snapshot`, `set_expose`, `set_for`, `tool_list`, `tool_load`, `set_tool`, `http_switch`, `http_token`, `http_rotate`, `connect`, `log_tail`, `set_start`, the `profile_*` commands, `safety` and the secret, switch, hook and telemetry commands, `verify_trust`, the extension commands, `open_portal`, `open_demo`, `notices`, `engine`, `menu_set`, `titlebar_set`) |
| `src-tauri/src/reveal.rs` | the window stays hidden until the page calls `app_ready` |
| `src-tauri/src/ui_scale.rs`, `src-tauri/src/desktop_entry.rs`, `src-tauri/src/system_wayland.rs`, `src-tauri/src/browser_menu.rs` | the family's modules: interface size as page zoom, the AppImage's menu entry, the system's Wayland libraries, the browser's right-click menu hidden inside extension panels |
| `src-tauri/build.rs`, `src-tauri/capabilities/`, `src-tauri/permissions/` | the commands the page may call |
| `src-tauri/tauri.conf.json` | `FormMCP`, `ai.nodemode.formmcp`, the version formcompiler reads |
| `build_app`, `build_app.bat` | building the app and its installers ([[Getting-Started]]) |

## How it works

At start, `run` checks for `mcp`; otherwise it builds the window. On Linux and Windows the window has no system decorations and the page draws FormMCP's titlebar, unless `desktop_titlebar` in settings (Settings, Use the desktop's titlebar on Linux) asks for the desktop's; an initialization script tells the page which before it paints. On macOS the window keeps its traffic lights and draws no menus; `menu_set` builds the global menu from the groups the page sends, and a chosen item comes back to the page as a `formmcp:command` event.

`engine` is the one entry the v0.17.0 window commands go through (`core/src/window.rs`); the Android app reaches the same table by running the engine program.

Each agent starts its own FormMCP, so the window learns what agents do by reading `log.jsonl` in FormMCP's settings folder (`log_tail`), not by talking to them.

## The contract

1. The shell adds no behaviour of its own; a new window command calls the engine.
2. The `mcp` short-cut must run before any window code, so an installed app works headless.
3. The family's modules are copied unchanged.
4. A new command the page calls is listed in `build.rs` and allowed in the capabilities.

## Gotchas

- The Linux AppImage once crashed at start on Wayland; since v0.16.0 it uses the system's Wayland libraries (`FORMMCP_BUNDLED_WAYLAND=1` keeps its own).
- On macOS, Connect is refused while the app runs from a mounted disk image ([[Manual-Connecting-Agents]]).
- FormMCP does not update itself; there is no updater in the shell. FormPortal updates it.

## Related

[[Architecture]] · [[Window]] · [[Releasing]]
