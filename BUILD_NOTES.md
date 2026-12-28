# BUILD_NOTES · formMCP

What was built, how it was checked, and the decisions behind it. Times are US Eastern.

## v0.18.2 · keys, shared app servers and calls that can be stopped · 2026-12-25

- What was built and why: core/HASHOUT_LOG.md, frontend/HASHOUT_LOG.md and src-tauri/HASHOUT_LOG.md, `#v0-18-2`. No new crate: libc, already used on macOS and in the lock file, is now used on every system but Windows.
- Checked on Linux: `npm ci`, `npm audit`, `npm run build`, the demos' type checks, `cargo check --locked` of the whole workspace, `cargo test --locked` of the engine and the command line, the notices check, the family list check, and the em dash and emoji check.
- Keys against a stand-in Secret Service on a private bus: replaced while it refuses and used after it works again, reads without writes, no keychain at all, a save during a move, a removal while it refuses, ten saves at once with all ten names in the settings.
- Calls and app servers with stand-in apps, over stdio and HTTP: cancelling a running, a waiting and a starting call, an agent that is gone, sessions that end, six agents connecting at once, apps that ignore their closed input.
- The window under Xvfb with WebKitGTK, in a throwaway home: Start, Apps, Clients (could not be read), Safety (a hook refused, then saved), the permission question (no answer, Not Now, Allow), Activity, its own HTTP server, demo 1, and closing it.
- Not run: a real keychain on any system, the packaged app, `formmcp.bat`, Windows, macOS and Android. The three demos are not rebuilt.

## v0.18.1 · right-click never opens the browser's menu · 2026-12-23

- What was built and why: frontend/HASHOUT_LOG.md and src-tauri/HASHOUT_LOG.md, `#v0-18-1`.
- Checked on Linux: `npm run build`, the demos' type checks, `cargo check --locked` of the desktop shell, and a real right mouse button in headless Chrome on every page of the window but Assistant, in Preferences, on the splash, and on the three demos with the shell's script.
- An extension's panel, with the shell's script for frames: form.ext's FormMCP template and a panel with every kind of control, in the dock and in a dialog in Chrome, and in the dock in WebKitGTK 2.52.6 with the `formext:` scheme. The browser's menu shows only in the panel's text fields, and a right-click menu of its own still opens.
- Not run: the Tauri shell and the packaged app, Android, Windows and macOS.

## v0.18.0 · run mcp, doctor, the encrypted fallback, a home page, Preferences in two panels · 2026-12-21

- What was built and why: core/HASHOUT_LOG.md and frontend/HASHOUT_LOG.md, `#v0-18-0`. aes-gcm 0.10 is the one new crate (Apache-2.0 or MIT); THIRD-PARTY-NOTICES.txt is regenerated for it and the six crates it brings.
- Checked with a throwaway FormPortal folder and no keychain: `doctor` with an app that names no program, one that answers and one that ends at once; an agent's `app_tools` call gets FormPortal's reason; a secret is kept, listed and removed, and its value is not in any file.
- The home page was checked in headless Chrome with a stand-in engine, in FORM-DARK and Paper at 1440 and 720 px and as a phone: every page, the side panel's edge, keys, hiding and reload, the check, the menus, and no layout shift at the start.
- Not run: the Tauri shell and the packaged app, a real keychain, Android, Windows and macOS.

## v0.17.1 · the Android APK compiles, Vite 8.3.8 · 2026-12-16

- 0.17.0's android extra failed in `:app:compileReleaseKotlin`: `Engine.kt` used `ProcessBuilder.Redirect.DISCARD`, which Android's `java.lang` does not have. The serving engine's output now goes to `/dev/null` (android/HASHOUT_LOG.md, section 3).
- Checked: `platforms;android-35` `android.jar` (platform-35_r02, SHA-1 checked) has `Redirect.to(File)`, `INHERIT` and `PIPE` but no `DISCARD`, and every other `Process` and `ProcessBuilder` call the shell makes. Not run: Gradle and the APK, as no Android SDK is installed here; the 0.17.1 release run is the test.
- Vite 8.3.8 for GHSA-p4f5-76q4-ffq7, the same change as the separate Vite pull request, so this one passes its checks: `npm ci`, `npm audit` (0), `npm run build` and `setup/notices.py --check` pass.

## v0.17.0 · the Android suite release · 2026-12-14

Branch `feat/android-suite-0.17.0`, from `main` at 0.16.1. Plan: the full suite sprint, contracts C1 to C8.

### Built

- C1, formVFX #57: `core/src/formportal_paths.rs` (`portal_root`, `apps_folder`, `install_path`) reads FormPortal's `preferences.json` (`app_folders`, then `apps_folder`, then `<root>/apps`) as `formportal/core/src/portal.rs` does. The file check compares an install with that folder plus the app id and names the folder when it refuses. `reach` shows each app's folder and recorded install.
- The family list: 47 apps, formMCP included, from the kept spec with the nine missing apps added in formadaptor's entry shape; C6's per-app fields carried under `suite`.
- C2 providers (`core/src/providers.rs`) with the nine presets, custom entries, keys in the keychain and the three wire formats, and an assistant panel that is off by default.
- C3 agent dock (`core/src/dock.rs`, `frontend/src/dock.ts`).
- C4 one command list (`frontend/src/commands.ts`), the own titlebar with its menu bar on Linux and Windows, the Linux desktop-titlebar setting, the macOS global menu built from the list.
- C5 Android (`android/`, `setup/build_android`): the window in a WebView, the engine as `libformmcp_cli.so`, HTTP for Termux agents in a foreground service, the Termux dock.
- C8 FormSlot bundled as `libformslot.so` with the GPL-3.0 notice entry.

### Decisions

- FormSlot's licence (owner's decision, plan Q29): FormSlot keeps GPL-3.0 and ships inside the Android build as its own separate program that FormMCP starts over MCP on stdio, never linked in. The APK's notices and `NOTICE.md` say: "The FormSlot code in Android builds of this app is licensed under GPL-3.0. Source: https://github.com/nodemode-dev/formslot". formMCP is itself GPL-3.0-only, so this changes nothing about its own licence.
- formMCP lists itself (work list); it never starts itself as a child.
- The C6 fields sit under `suite` in formMCP's own list because the list's `mcp` is already a bool.
- On Android the window's commands run the engine program once each (`formmcp-cli engine`), so the desktop shell and Android share `core/src/window.rs`.

### Not done, and why

- On Android, other Form apps' engines are found through C9's engine provider (shared reference `EngineProvider.kt` and `engine-provider.xml`, written here) but not yet called: `app_tools` and `call_app` reach only the bundled FormSlot. Only apps signed with FormMCP's key answer; one signed with another key is named. Packages come from the family list's `suite.android.package` (formadaptor 0.5.1), else `ai.nodemode.<id>`.
- C10: the skill's tag-shaped placeholders are written `[id]`.
- The Android dock asks Termux at run time which agents it has (shared `Termux.kt`); no device run was made here.
- No APK was built here (orchestrator's brief update): formcompiler builds it. The Kotlin was not compiled here.
- The nine new apps' `release` is null in the kept spec until formadaptor's next run, as their GitHub releases could not be read from the build session.

### Checked

See the PR text (`Checks`) for the exact commands and results of this version.
