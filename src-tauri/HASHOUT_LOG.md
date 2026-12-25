# HASHOUT_LOG · src-tauri · formMCP

Living log for formMCP's desktop shell. Source files stay comment-free; what they would have said lives here.

Current build version: v0.18.2
Last updated: 2026-12-25 · v0.18.2 a hook whose program cannot be started is refused, and formmcp.bat waits for the window's interface server and stops it (#v0-18-2)
Last updated: 2026-12-23 · v0.18.1 the browser's right-click menu hidden inside extension panels and in the demo windows (#v0-18-1)
Last updated: 2026-12-21 · v0.18.0 the program answers `run mcp`, `mcp` and `--mcp` through the core's `run_from`, and `secret_set` says where the value is kept (../core/HASHOUT_LOG.md #v0-18-0)
Last updated: 2026-12-16 · v0.17.1 no shell change
Last updated: 2026-12-14 · v0.17.0 the undecorated window on Linux and Windows, the macOS menu from the command list, the engine command; 2026-12-11 · v0.16.1 no shell changes; v0.16.0 the descriptions name five programs, the AppImage uses the system's Wayland libraries, the interface size engine and the macOS View menu's zoom items, the AppImage's applications menu entry; 2026-11-30 · v0.15.1 no shell changes beyond the version; v0.15.0 the notices ship with the app, and small command changes that follow the core's fixes since v0.14.1 (see those commits); 2026-11-20 · v0.14.1 no shell changes; v0.14.0 no shell changes; v0.13.0 no shell changes; 2026-11-19 · v0.12.0 the descriptions name four programs; 2026-11-19 · v0.11.0 no shell changes; 2026-11-11 · v0.10.4 no shell changes; 2026-11-10 · v0.10.3 profile_import stores app ids; 2026-11-10 · v0.10.2 no shell changes; 2026-11-09 · v0.10.0 demo windows, the Help menu and the command list; 2026-11-07 · v0.9.1 no shell changes (Greg's README note on FormPortal updates); v0.9.0 the formext protocol and the extension commands; v0.8.4 no shell changes (demos 2 and 3 in demos/); v0.8.3 the macos-private-api feature; v0.8.2 the splash, the rounded card and the reveal; v0.8.1 no shell changes (real media in the demo); v0.8.0 no shell changes (the browser demo in demo/); 2026-11-04 · v0.7.8 no shell changes (README in the Form family template, Mackin's #6, merged with main); v0.7.7 no shell changes (README only); 2026-11-03 · v0.7.6 the bundle names the publisher and the licence; 2026-10-25 · the safety commands; profiles and start policies; HTTP inside the window, agents and tool switches; the window's commands; the shell, and `formmcp mcp` without a window

## v0.18.2 · a hook that cannot start, and the Windows source launcher {#v0-18-2}

### lib.rs · hook_set checks the program
- refers-to: src/lib.rs :: hook_set · ../core/src/hooks.rs :: startable · ../core/HASHOUT_LOG.md#v0-18-2
- kind: fix
- logged: v0.18.2 · 2026-12-25

Only a line that changed is checked. The panel saves both hooks with one button, and a hook saved by an older version, or whose program is on a drive that is away, must not stop the person from changing the other one.

### formmcp.bat · the interface server is waited for and stopped
- refers-to: ../formmcp.bat · ../formmcp :: stop · ../frontend/vite.config.ts :: strictPort
- kind: fix
- logged: v0.18.2 · 2026-12-25

The shell script had both already. PowerShell starts the server because `start /b` gives no process id, and `taskkill /T` needs one to end npm together with the node it starts; a server that is left over keeps port 5620, and the next start fails on `strictPort`. The wait tries `localhost`, which Vite may answer on IPv6 only. Not run: written without a Windows computer.

## v0.18.1 · right-click never opens the browser's menu {#v0-18-1}

### browser_menu.rs, lib.rs · the same rule inside an extension's panel
- refers-to: src/browser_menu.rs (new) :: FRAMES · src/lib.rs :: run (main window builder) · ../frontend/src/ext/host-bridge.ts :: ExtensionHost.mount · ../frontend/HASHOUT_LOG.md#v0-18-1
- kind: fix
- logged: v0.18.1 · 2026-12-23

A panel is a sandboxed `formext:` page that the window cannot reach, so the browser's menu still opened inside it. The shell can do what the page cannot: `initialization_script_for_all_frames` runs `FRAMES` in every frame of the main window before the panel's own scripts. In the window's own page it does nothing, since that page has the rule already, and it listens on the window, after the panel's own handlers, so a right-click menu that an extension draws still opens. The sandbox, the content security policies and the permissions are as they were, and nothing is written into the extension's files. The demo windows do not get it: their stand-in engine answers no extension command, so no panel can open there. The file is the same in every Form app that has it.

### lib.rs · the demo windows hide it from the shell
- refers-to: src/lib.rs :: DEMO_RIGHT_CLICK, demo_window · ../frontend/HASHOUT_LOG.md#v0-18-1
- kind: fix
- logged: v0.18.1 · 2026-12-23

The three demos are finished pages that also open in anybody's browser, where the right-click belongs to the visitor, and they are not rebuilt for this version. So their pages stay as they are, and the shell adds the rule with an initialization script only when it shows one in FormMCP's own window. It is the window's rule (`frontend/src/browser-menu.ts`) in one line: the menu stays where text is typed.

## v0.17.0 · the Android suite release {#v0-17-0}

### lib.rs, build.rs, capabilities/default.json · the menus from one command list, the own titlebar, one engine command
- refers-to: src/lib.rs :: engine, menu_set, native_menu, MenuGroup, MenuEntry, titlebar_set, own_titlebar, run (main window builder, on_menu_event) · build.rs :: COMMANDS · capabilities/default.json
- kind: change
- logged: v0.17.0 · 2026-12-14

Contract C4. On Linux and Windows the main window is built with `decorations(false)` and the window draws its own titlebar; on Linux, `desktop_titlebar` in `settings.json` (Settings, Use the desktop's titlebar) builds it with the desktop's titlebar instead, and `titlebar_set` changes the running window with `set_decorations`. An initialization script gives the page `__FORMMCP_CHROME__` (`os`, `own`) before it paints, so the first frame already has the right bar. On macOS the window keeps its traffic lights and draws no menus; `menu_set` builds the global menu from the groups the window sends (its command list): the app menu with About, Services, Hide and Quit, then File, Edit, View, Agents, Window and Help. Edit's and Window's standard items are Tauri's predefined items so the text fields and the window behave natively; every other item is `cmd:<id>` and comes back to the window as `formmcp:command`. The old macOS menu (Help's demo items and View's zoom items added to Tauri's default menu) is replaced by those same commands. `engine` passes one command to `formmcp_core::window::call` off the main thread, so the provider, dock and assistant calls never hold up the window. The window gets the core window permissions its titlebar needs: minimise, toggle maximise, close, start dragging, start resize dragging and the two state reads.

## v0.16.0 · the FormAI suite release {#v0-16-0}

### tauri.conf.json, Cargo.toml · the descriptions name five programs
- refers-to: tauri.conf.json :: bundle.shortDescription · Cargo.toml :: package.description
- kind: change
- logged: v0.16.0 · 2026-12-11

Grok joins Claude Code, Codex, Cursor and Antigravity in the bundle's short description and the crate's description. The shell's commands take the agent list from the core (`CLIENTS`, `CLIENT_KEYS`), so `snapshot`, `connect`, `set_for` and the profile commands know Grok with no change here.

### system_wayland.rs, lib.rs · the Linux AppImage uses the system's Wayland libraries
- refers-to: src/system_wayland.rs :: use_system_wayland, system_dirs, fits, preloaded · src/lib.rs :: run
- kind: fix
- logged: v0.16.0 · 2026-12-11

The AppImage carries libwayland-client, -cursor, -egl and -server from the build machine; a newer system's Mesa EGL driver needs its own newer copy, and with the bundled one found first WebKitGTK stops at start with `EGL_BAD_PARAMETER`. The family's fix (FormVis 2.10.1) is copied as it is, with `FORMMCP_BUNDLED_WAYLAND=1` as the opt-out and `formmcp:` in its one message: when `APPDIR` is set and the AppImage carries a Wayland library the system also has for this processor, the window starts itself once more with the system's copies in `LD_PRELOAD`. It runs in `run` right after the `mcp` branch, so `formmcp mcp` from an AppImage (an agent's stdio server, no window) is never started twice, and before `reveal::mark_launch`, so the splash timing counts from the start that stays. deb, rpm and the other systems do nothing.

### ui_scale.rs, lib.rs, build.rs, capabilities · the interface size is the window's page zoom
- refers-to: src/ui_scale.rs :: saved, apply, ui_scale_get, ui_scale_set · src/lib.rs :: run (on_page_load, invoke_handler) · build.rs :: COMMANDS · capabilities/default.json :: allow-ui-scale-get, allow-ui-scale-set, core:webview:allow-set-webview-zoom
- kind: change
- logged: v0.16.0 · 2026-12-11

The family's `ui_scale.rs`, copied as it is: the scale (50 to 200%) is kept in `ui-scale.json` in the app's config folder and applied with the web view's own zoom, so text stays sharp and each monitor's scaling still applies on top. `on_page_load` applies it to every web view as its page loads (the main window, a reload, a demo window), so nothing paints at the wrong size first; the splash is left at 100%, because it is a fixed 360 by 200 card that a larger zoom would clip. The window had no page load handler before, so there is nothing to chain.

### lib.rs · Zoom In, Zoom Out and Actual Size in the macOS View menu
- refers-to: src/lib.rs :: ZOOM_ITEMS, demos_menu
- kind: change
- logged: v0.16.0 · 2026-12-11

formMCP sets a menu on macOS only (Linux and Windows windows have no menu bar, and the keys and Settings cover them). The default menu's View submenu is found by its title and gets a separator and the three items; a click sends `formmcp:zoom` with `in`, `out` or `reset` to the main window, which changes the scale through the same code as the keys. The items have no accelerators: the window's own key handler answers Cmd `+`, `-` and `0`, and a menu accelerator as well would zoom twice. When the default menu has no View submenu nothing is added.

### desktop_entry.rs, lib.rs, Cargo.toml, build.rs, capabilities · the AppImage adds itself to the applications menu
- refers-to: src/desktop_entry.rs :: Spec, Outcome, DesktopEntry, sync, status, set_enabled · src/lib.rs :: DESKTOP, desktop_entry_status, desktop_entry_set, run (setup) · Cargo.toml :: serde · build.rs :: COMMANDS · capabilities/default.json :: allow-desktop-entry-status, allow-desktop-entry-set
- kind: change
- logged: v0.16.0 · 2026-12-11

The family's `desktop_entry.rs`, copied as it is (it needs `serde`'s derive, already in the lock file through the core, so `Cargo.lock` only gains the edge). `DESKTOP` names the bundle identifier `ai.nodemode.formmcp`, FormMCP, a one-line comment (the catalogue's summary names three agents, so the comment names the five) and `Development;Utility;`. On Linux the state is managed and `sync` runs in `setup`, which comes after the Wayland restart in `run`; from a deb or rpm, or without `APPIMAGE`, it does nothing. Both commands exist on every system: elsewhere they answer `{ outcome: none, appimage: false, enabled: false, path: "" }`. `desktop_entry_set` answers with the status after the change, so the window shows one shape.

## Unreleased · the notices ship with the app {#notices}

### tauri.conf.json, lib.rs, build.rs, capabilities · THIRD-PARTY-NOTICES.txt is a resource and a command
- refers-to: tauri.conf.json :: bundle.resources · src/lib.rs :: notices · build.rs :: COMMANDS · capabilities/default.json :: allow-notices
- kind: change
- logged: unreleased · 2026-11-29

The bundle carries `THIRD-PARTY-NOTICES.txt` beside `LICENSE` and `NOTICE.md`; `setup/notices.py --check` fails while the resource entry is missing. The `notices` command reads it through `formmcp_core::notices::text` with the app's resource folder and is allowed for the main window only, like every other command.

## v0.12.0 · four agent programs {#v0-12-0}

### Cargo.toml, tauri.conf.json · the descriptions name four programs
- refers-to: src-tauri/Cargo.toml :: description · src-tauri/tauri.conf.json :: bundle.shortDescription
- kind: change
- logged: v0.12.0 · 2026-11-19

Both say "Claude Code, Codex, Cursor and Antigravity". No shell code changed: `snapshot` lists `CLIENTS` and `connect` parses the client's name through the engine, so the fourth client and the engine's finder for Claude Code reach the window with no change here (see core/HASHOUT_LOG.md). A window opened from the Dock or a launcher is the case the finder is for. Not compiled here (the shell needs WebKitGTK, which is not installed), so the first compile is the release build.

## v0.10.3 · profile_import stores app ids {#v0-10-3}

### lib.rs · profile_import passes the app's id to read_profile
- refers-to: src-tauri/src/lib.rs :: profile_import · core/src/settings.rs :: read_profile
- kind: fix
- logged: v0.10.3 · 2026-11-10

`settings::read_profile` now asks for the app's id instead of a yes or no, so an imported profile that names an app by display name or another casing is stored under the id that the switches compare (see the core log, v0.10.3). The window's import passes `family.get(id).map(|a| a.id.clone())`, the same closure as the CLI. Not compiled here (the shell needs WebKitGTK, which is not installed); the CLI's identical call compiles and was run.

## v0.10.0 · demo windows, the Help menu and the command list {#v0-10-0}

### lib.rs · open_demo, demo_window, demos_menu
- refers-to: src-tauri/src/lib.rs :: DEMOS, demo_window, open_demo, demos_menu, run (setup, generate_handler)
- kind: decision
- logged: v0.10.0 · 2026-11-09

A demo opens in a window of its own (`demo-window`, `demo-connect`, `demo-safety`; a second Open focuses the one already there) on the bundled page, titled "FormMCP demo: ...", so the person's FormMCP window is never replaced and closing the demo window is the way out. On macOS the shell sets Tauri's default menu with three items appended to its Help submenu ("Demo: the window and the Lab" and the rest), which call the same `demo_window`; on Windows and Linux the window has no menu bar today and none is added, so the Demos button is the way there.

### build.rs, capabilities/default.json · the app's commands only for the splash and main windows
- refers-to: src-tauri/build.rs :: COMMANDS, main · src-tauri/capabilities/default.json :: permissions
- kind: decision
- logged: v0.10.0 · 2026-11-09

The demo pages replace `window.__TAURI__` with their shim before the window code runs, so they never call the app; but Tauri lets every window call every app command unless the app declares them. build.rs now declares the commands through `AppManifest::commands`, and the default capability grants `allow-<command>` for each to `splash` and `main` only. A demo window matches no capability, so even a page that reached `__TAURI_INTERNALS__` directly could not read or change formMCP's settings, the agents' files, the keychain or HTTP. A new command must now be added to `COMMANDS` and to the capability, or the window is refused it. Not compiled in this round (the shared machine ran out of disk during `cargo check`); the menu and window calls were read against tauri 2.12.5 (`Menu::default`, `HELP_SUBMENU_ID`, `Submenu::items` and `append`, `MenuItem::with_id`, `on_menu_event`) and tauri-build 2.7.4 (`AppManifest::commands`, which names permissions `allow-` plus the command with hyphens). The lead compiles it before release.

## v0.9.0 · the formext protocol and the extension commands {#v0-9-0}

### lib.rs, tauri.conf.json · formext://, window commands, frame-src
- refers-to: src-tauri/src/lib.rs :: formext_file, run (register_asynchronous_uri_scheme_protocol), extensions_list, extensions_stamp, extension_requests, extension_finish, extension_save, open_portal, settings_mark, settings_restore · src-tauri/tauri.conf.json :: app.security.csp
- kind: decision
- logged: v0.9.0 · 2026-11-07

formMCP's window has no HTTP server of its own (the MCP one needs a token a sandboxed frame cannot send), so extension files come from the custom protocol `formext`, registered asynchronously so a large file is read off the main thread. The handler is thin: `extensions::answer` resolves and checks, the shell reads the file and copies the headers; HEAD gets GET's status and headers with no body (section 4 lets both through); any other method, and any file that cannot be read, is a 404 with the safe headers and no body. The window's CSP gains `frame-src formext: http://formext.localhost` (the second is how Tauri addresses custom protocols on Windows); without it `default-src 'self'` would block the frames. Tauri's own initialisation scripts are main-frame only in 2.12 (`for_main_frame_only: true` in its webview manager), so nothing is injected into an extension's frame. The new commands need no permission entries, as before. Not compiled here (no GTK on this machine); the protocol and command signatures were read against tauri 2.12.5's `register_asynchronous_uri_scheme_protocol` and `UriSchemeResponder::respond`, and the logic they call is in core, which was built and tested.

## v0.8.3 · the macos-private-api feature {#v0-8-3}

### Cargo.toml · tauri features
- refers-to: src-tauri/Cargo.toml :: dependencies.tauri
- kind: decision
- logged: v0.8.3 · 2026-11-07

0.8.2 set `macOSPrivateApi: true` in tauri.conf.json (the transparent splash needs it) but left the tauri crate without the matching `macos-private-api` feature; tauri-build refuses a config that enables the private API when the feature is off, so the app would not have built. The feature is now on, as in formvis. Features do not change Cargo.lock. Not compiled here.

## v0.8.2 · the splash, the rounded card and the reveal {#v0-8-2}

### reveal.rs, lib.rs, tauri.conf.json, Cargo.toml, capabilities/default.json · splash window, reveal timing, macOS corner mask
- refers-to: src-tauri/src/reveal.rs :: mark_launch, conceal, app_ready, show_main, set_seen, round_splash; src-tauri/src/lib.rs :: run; src-tauri/tauri.conf.json :: app.windows, app.macOSPrivateApi
- kind: decision
- logged: v0.8.2 · 2026-11-07

Parity with formvis's shell (owner: all thirteen apps get the same splash and rounded corners). reveal.rs is formvis's, minus the traffic-light call (formMCP keeps the native title bar): the splash holds for at least 2.6 s from launch, its bar completes in 220 ms, the main window then appears whole and the splash closes; after 20 s the window shows anyway. The splash window comes from tauri.conf.json (360x200, undecorated, transparent, no shadow, hidden until `round_splash`, which on macOS makes the window non-opaque and masks its content layer to a 16 px radius). The main window moved from the config to `run`, built hidden on macOS (then on screen at alpha 0, clicks passing through) and visible elsewhere, with the family's dark ground (20, 22, 27) as its background in place of formvis's 10, 10, 10, so it matches the page's `--ground` and no white or off-colour frame shows. Size, minimum size and centring are as they were. The page calls `app_ready` three frames after it removes `booting`; the build's commands need no permission entries (build.rs lists none), and the capability now names the splash window. objc2 0.6 and objc2-app-kit 0.3 are macOS-only dependencies (MIT or Apache-2.0; already in the tree through Tauri). Not compiled: cargo check was skipped on the shared machine; the Rust was read against formvis's reveal.rs and main.rs.

## v0.7.6 · the publisher and the licence in the bundle {#publisher}

### tauri.conf.json, Cargo.toml · publisher, copyright, license, licenseFile, authors
- refers-to: src-tauri/tauri.conf.json :: bundle.publisher, bundle.copyright, bundle.license, bundle.licenseFile; Cargo.toml :: workspace.package.authors
- kind: decision
- logged: v0.7.6 · 2026-11-03

The launch punch list (2026-11-03): the About of a downloaded app says NodeAgentc, Inc., not nodemode-ai, and lists the licence. formMCP has no About of its own: on macOS the application menu's About panel reads the bundle's copyright, and Tauri's default About metadata takes its authors from `bundle.publisher`; tauri-build writes `CompanyName` from `bundle.publisher` into the Windows version resource, and the .deb's Maintainer is the crate's `authors`. The bundle now names the publisher, `licenseFile` points at the LICENSE at the root (`../LICENSE` from `src-tauri`) beside the `license` (GPL-3.0-only) it already named, and `authors` is the company. Checked here: the JSON parses; no build was run.

## v0.7.0 · the safety commands {#v0-7-0}

### lib.rs · safety, secret_set, secret_remove, safety_switch, hook_set, telemetry_set, verify_trust
- refers-to: src-tauri/src/lib.rs :: safety_now, safety_after, safety, secret_set, secret_remove, safety_switch, hook_set, telemetry_set, verify_trust
- kind: decision
- logged: v0.7.0 · 2026-10-25

Every command runs on a blocking thread (the keychain can take a moment, and on Linux asks D-Bus) and answers with the whole safety state, so the page has one render path. `secret_set` checks the app id against the family list; the value goes straight to the keychain and is not returned. The hook command is split before saving, so a bad line is refused at once. Checked in the real window under Xvfb with GNOME Keyring on the session bus: a secret kept through the form appeared in `secret-tool` and `secret list`, and not in settings.json.

## v0.6.0 · profiles and start policies {#v0-6-0}

### lib.rs · set_start, profile_use, profile_save, profile_delete, profile_export, profile_import, profiles_of
- refers-to: src-tauri/src/lib.rs :: snapshot_now, profiles_of, set_start, profile_use, profile_save, profile_delete, profile_export, profile_import
- kind: decision
- logged: v0.6.0 · 2026-10-25

`snapshot` now separates an agent's own switch (`off_for`) from what its profile turns off (`profile_off_for`), gives each app's own start policy, and lists the profiles with counts and the agents using each. `profile_import` takes the file's text from the page and checks it against the bundled family list; `profile_export` writes to the Downloads folder and returns the path. Checked in the real window: FormPortal set to start with the session, HTTP started, and an HTTP session from outside started FormPortal's real server in the background (logged "with the session", 33 tools).

## v0.5.0 · HTTP inside the window, agents and tool switches {#v0-5-0}

### lib.rs · Http state, set_for, tool_list, tool_load, set_tool, http_switch, http_token, http_rotate
- refers-to: src-tauri/src/lib.rs :: Http, http_state_of, snapshot, set_for, tool_rows, tool_list, tool_load, set_tool, http_switch, http_token, http_rotate, run
- kind: decision
- logged: v0.5.0 · 2026-10-25

The shell manages one `Http` slot holding the running `http::Server`; `http_switch` starts it on the configured port or stops it, and it ends with the window, so HTTP never outlives the app (checked: the port closed when the real window was stopped). `tool_load` builds a throwaway `Gateway` off the main thread, starts the app once to record its tool names, and drops it, which ends the app's server. `http_token` returns the token only for the clipboard. `formmcp mcp` takes `--client` here as in the CLI.

Process note: these changes were first written as a whole new `lib.rs`; that file was restored from git and the same changes made again as region edits before anything was committed.

## v0.4.0 · the window's commands {#v0-4-0}

### lib.rs · snapshot, set_expose, connect, log_tail
- refers-to: src/lib.rs :: snapshot_now, snapshot, set_expose, connect, log_tail
- kind: decision
- logged: v0.4.0 · 2026-10-24

`snapshot` gathers, off the main thread (`spawn_blocking`, since the catalogue may wait up to 8 s on the network and `claude mcp get` starts a process): the family from the catalogue over the built-in list, each app's install state, route, version and switch, the three clients' states, whether FormPortal is on this computer, and whether `FORMMCP_EXPOSE` overrides the saved switches. `set_expose` writes only `settings.json` (read without the environment override, so a session variable never gets saved). `connect` adds or removes formMCP in one client with this program and `mcp` as the launcher, so an installed copy registers itself. `log_tail` passes the activity log through. The window is 900 by 780 (minimum 560 by 560) to hold the clients strip, the list and the activity panel. Checked under Xvfb with a scratch home and a real session's log: the window shows the clients, every app's local line, the status line, the activity rows and the source.

## v0.1.0 · the shell {#v0-1-0}

### lib.rs · `mcp` before any window code
- refers-to: src/lib.rs :: run
- kind: decision
- logged: v0.1.0 · 2026-10-24

When the first argument is `mcp`, `run` serves MCP on stdio through `formmcp_core::mcp::serve` and exits before `tauri::Builder` is touched, so no window, webview or event loop is created. That makes the installed program its own MCP launcher, which is what the family plan's Q9 recommends for every app (formcompiler's `agents.mcp_launch`). On Windows the release binary is a GUI-subsystem program; a client that starts it with pipes still gets stdin and stdout.

### tauri.conf.json · one window, no plugins
- refers-to: tauri.conf.json, capabilities/default.json
- kind: rationale
- logged: v0.1.0 · 2026-10-24

One `main` window, 820 by 640, resizable down to 520 by 420, `backgroundColor` set to the dark ground so the native window never shows white before the page paints. The page needs no Tauri command, so the capability is `core:default` only and no plugin is linked. The identifier is `ai.nodemode.formmcp` (family plan, Q5). Bundle resources carry `LICENSE` and `NOTICE.md`. Icons in `icons/` are generated from `assets/formmcp_icon.png` with `npx tauri icon` (desktop sizes kept; the Android and iOS folders it also writes were removed).

Checked: `cargo build --workspace --locked` with no warnings, and the debug window launched under Xvfb against the dev server, alive after 12 seconds, showing the list.
