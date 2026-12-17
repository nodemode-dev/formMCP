# Android

FormMCP for Android (from v0.17.0, `ai.nodemode.formmcp`) runs the same window in an Android WebView and the same Rust engine, built for Android as a separate program. It serves agents that run on the device in Termux over local HTTP, in a foreground service. It uses **no Chaquopy and no Python**: the engine is `formmcp-cli` compiled for `aarch64-linux-android` and shipped as `libformmcp_cli.so`. It needs Android 14 or later on 64-bit Arm. v0.17.0's APK failed to build (`Engine.kt` used `ProcessBuilder.Redirect.DISCARD`, which Android lacks); v0.17.1 fixes it and the release index lists `formmcp-0.17.1-android-arm64.apk`. **In testing:** it has not been run on a device. `android/README.md` and `android/HASHOUT_LOG.md` are the shell's own notes.

## Layout

| Path | What lives there |
| --- | --- |
| `android/app/src/main/java/ai/nodemode/formmcp/MainActivity.kt` | the WebView, the window's commands (`engine <command>`), the dock and Termux, provider keys handed to the engine for one call |
| `android/app/src/main/java/ai/nodemode/formmcp/Engine.kt` | running the engine program, and `serve` inside the foreground service |
| `android/app/src/main/java/ai/nodemode/formmcp/Files.kt` | provider keys, encrypted with a key in Android's keystore |
| `android/app/src/main/java/ai/nodemode/formmcp/EngineProvider.kt`, `Termux.kt` | the family's engine discovery and Termux bridge |
| `android/app/src/main/java/ai/nodemode/formmcp/FormmcpApp.kt` | the application |
| `setup/build_android`, `setup/notices_android.py` | the build; the APK's notices |

## How the APK is built

```sh
setup/build_android 0.17.1
```

It needs Java 17, the Android SDK (`ANDROID_SDK_ROOT`), Node 22, Rust with the `aarch64-linux-android` target and a FormSlot checkout (`FORMSLOT_SRC`, default `../formslot`); it installs NDK 28.2 unless `NDK_HOME` names one. It builds the window, `formmcp-cli` and FormSlot for Android, and Gradle. The result is `release-dist/formmcp-<version>-android-arm64.apk`, signed with the release key when the `FORMAI_ANDROID_KEY*` variables are set (`FORMAI_ANDROID_KEYSTORE`, `FORMAI_ANDROID_KEYSTORE_PASSWORD`, `FORMAI_ANDROID_KEY_ALIAS`, `FORMAI_ANDROID_KEY_PASSWORD`) and with Android's debug key otherwise.

In a release, formcompiler's `android` extra (experimental) runs `setup/build_android "$FORMCOMPILER_VERSION"` on ubuntu-24.04 with Java 17 and the Rust Android target. A failed experimental extra does not block the desktop release, which is how v0.17.0 shipped without an APK. There is no Android workflow in this repository, and no APK was built in the project's own sessions (`BUILD_NOTES.md`).

## What works and what does not

| Works (as written; untested on a device) | Not on Android |
| --- | --- |
| `family_apps`, `suggest_app`, the window, the list | calling other Form apps' engines: found through the engine provider, shown when signed with the same key, but `app_tools` and `call_app` reach only the bundled FormSlot |
| HTTP for Termux agents on 127.0.0.1:5625, Copy setup with a `claude mcp add` line | the five agent cards (Termux's files are private to Termux) |
| The Agents panel: Termux's Claude Code, Codex, OpenCode, Grok Build; Ollama by address; providers; the Assistant | app secrets, hooks, tracing, profile import and export, the file check, extensions ("Not available on Android") |
| FormSlot as its own program over stdio (route `bundled`) | FormSlot on folders FormMCP cannot read |

## Saving

The family rule is that every Android save goes through ACTION_CREATE_DOCUMENT. FormMCP for Android has no save at all: the shell has no save path, and profile export, the desktop's only file save, answers "Not available on Android". If profile export comes to Android, it must go through ACTION_CREATE_DOCUMENT. Known gap.

## The contract

1. The window's commands go through the engine program (`engine <command>`), so Android and the desktop share `core/src/window.rs`.
2. `Termux.kt` and `EngineProvider.kt` are the family's shared files; change only their package line.
3. FormSlot is GPL-3.0 and ships as its own program, started over MCP on stdio, never linked in; the APK's notices say so.
4. Provider keys reach the engine for one call only.

## Related

[[Architecture]] · [[Manual-Android-and-Touch]] · [[Releasing]]
