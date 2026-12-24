# FormMCP for Android

FormMCP on Android tablets, Samsung DeX, Chromebooks and phones. It serves the agents that run on the device, in Termux, the way the desktop app serves Claude Code, Codex and the others on a computer.

## How it works

| Part | What it is |
| --- | --- |
| Engine | `formmcp-cli`, the same Rust engine as the desktop, built for `aarch64-linux-android` and shipped as `libformmcp_cli.so`. The app runs it as a separate program: `engine <command>` for each window call, and `serve` for agents. |
| Serving agents | HTTP on the desktop: Agents' HTTP switch starts `serve` on `127.0.0.1:5625` with its access token, inside a foreground service with its notification, so Android keeps it running while an agent uses it. Stop it from the window or the notification. |
| Window | `frontend/dist`, loaded from the APK's assets at `https://appassets.androidplatform.net` in an Android WebView. A start-of-document script gives the page `window.__FORM_PLATFORM__` (`os`, `form`: desktop, tablet or phone) and the `invoke` the window already uses; its messages go through a channel limited to that one origin. |
| FormSlot | `nodemode-dev/formslot` built for `aarch64-linux-android` as `libformslot.so`, its own program, started over MCP on stdio as the `formslot` app (route `bundled`). GPL-3.0; see `NOTICE.md`. |
| Provider keys | Kept by the app, encrypted with a key in Android's keystore, and given to the engine for one call only. |
| Shell | `app/src/main/java/ai/nodemode/formmcp/`: `MainActivity` (the WebView, the window's commands, the dock and Termux), `Engine` (the engine program and the foreground service), `Files` (the provider keys) and `FormmcpApp`. |

## Agents in Termux

The Agents panel lists those of Claude Code, Codex, OpenCode and Grok Build that Termux reports on its PATH, Ollama by its address, and the language model providers. Cursor and Antigravity have no Android build and are not listed. To ask Termux and start its agents, Termux needs two things set once:

1. Settings, Apps, FormMCP, Permissions: allow "Run commands in Termux environment".
2. In Termux: `echo "allow-external-apps=true" >> ~/.termux/termux.properties`, then `termux-reload-settings`.

Until both are set, the panel shows these two steps instead of the agents.

To connect an agent in Termux to FormMCP, turn HTTP on and use Copy setup: it gives the address, the access token header and a ready `claude mcp add` line.

## What works differently from the desktop

- Other Form apps' engines are found, not yet called. Each Form app publishes its running engine through a provider that answers only apps signed with the same key (contract C9, `EngineProvider.kt`); FormMCP asks every installed Form app of its family list and shows which engines answer. An app signed with another key cannot answer, and the window names it. `app_tools` and `call_app` still reach only the bundled FormSlot; calling a found engine's MCP over HTTP is the next step. `family_apps` and `suggest_app` work in full.
- The five agent cards (connecting Claude Code, Codex, Cursor, Antigravity and Grok by their config files) are hidden: those files live in Termux's private storage, which FormMCP cannot write. Copy setup is the way to connect.
- Secrets for apps, hooks, tracing, profiles' import and export, the file check of FormPortal installs and extensions are desktop parts and say "Not available on Android".
- FormSlot can index only folders FormMCP itself can read, not a project in Termux's home.

## Build

```bash
setup/build_android 0.18.1
```

It needs Java 17, the Android SDK (`ANDROID_SDK_ROOT`), Node 22, Rust with the `aarch64-linux-android` target and a FormSlot checkout (`FORMSLOT_SRC`, default `../formslot`); it installs NDK 28.2 unless `NDK_HOME` names one. The result is `release-dist/formmcp-<version>-android-arm64.apk`, signed with the release key when the `FORMAI_ANDROID_KEY*` variables are set and with Android's debug key otherwise.

## Requirements

Android 14 (API 34) or newer, 64-bit Arm (`arm64-v8a`).
