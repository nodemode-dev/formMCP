# BUILD_NOTES · formMCP

What was built, how it was checked, and the decisions behind it. Times are US Eastern.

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
