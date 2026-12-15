# android HASHOUT_LOG

Living log for the Android shell, v0.17.0. The Kotlin carries no comments; the reasons live here, anchored by file and symbol.

## Org navi map

```
settings.gradle.kts, build.gradle.kts   one app module; AGP 8.13.2, Kotlin 2.2.21, Gradle 8.14.3, Java 17
app/build.gradle.kts                    version from src-tauri/tauri.conf.json or -PformmcpVersion, minSdk 34, arm64-v8a, signing, staged assets and jniLibs
app/src/main/AndroidManifest.xml        one activity, the foreground service (specialUse), Termux's RUN_COMMAND, loopback-only cleartext
app/src/main/java/ai/nodemode/formmcp/  FormmcpApp, Engine and EngineService, MainActivity, Files
staged/                                 written by setup/build_android, never committed: assets/web, assets/notices, jniLibs
```

## 1. FormPDF's shell without Chaquopy · v0.17.0 (the whole folder)

kind: feat · logged: v0.17.0 · 2026-12-14

Contract C5 copies FormPDF's layout. formMCP's engine is Rust, not Python (group D), so there is no Chaquopy plugin: `formmcp-cli` is built for `aarch64-linux-android` and shipped in `jniLibs` as `libformmcp_cli.so`, the way C5 ships group C's Go servers. `useLegacyPackaging` and `extractNativeLibs` are on so the program is a real file in `nativeLibraryDir` that `ProcessBuilder` can start. The window is not served by the engine (formMCP's engine serves only MCP), so `WebViewAssetLoader` serves `frontend/dist` from the APK's assets under the loader's https origin.

## 2. The window's commands go through the engine program · MainActivity.answer, engineCommand; Engine.call

The window calls `invoke(command, args)` as it does under Tauri. A start-of-document script, limited to the asset origin, defines that `invoke` over `WebViewCompat.addWebMessageListener`, which only that origin's main frame can reach (a `JavascriptInterface` would be reachable from any frame). Each call runs `libformmcp_cli.so engine <command> <args>` once, on one of two worker threads, with `HOME`, `FORMMCP_HOME` and the XDG folders inside the app's private storage, and posts back the JSON or the error. The commands that need Android itself (the HTTP switch, the notices, FormPortal, the dock, provider keys) are answered here; desktop-only commands answer "Not available on Android".

## 3. Serving agents: a foreground service · EngineService; Engine.serve, running, httpState

Agents in Termux connect over HTTP, the transport formMCP already has with its token, Host and Origin checks. Android stops background work, so `serve` runs inside a foreground service of type `specialUse` with an ongoing notification and a Stop action, from the moment HTTP is switched on until it is switched off or stopped from the notification. Its output is discarded, so nothing it prints is kept.

## 4. Provider keys · Files.keep, key, forget; MainActivity.keyEnv, withKeys

The keychain crate has no Android store, so keys are AES-GCM sealed with a key that never leaves Android's keystore, in `files/provider-keys.json`. The engine sees a key only in the environment of the one call that needs it (`provider_models`, `assistant_send`), and the window only learns whether one is kept.

## 5. The agent dock on Android · MainActivity.dock, dockStart, steps

C3: Claude Code, Codex, OpenCode and Grok Build start in Termux through `com.termux.RUN_COMMAND`, which needs FormMCP to hold `com.termux.permission.RUN_COMMAND` and Termux's `allow-external-apps=true`. The permission can be checked, the property cannot (it is in Termux's private storage), so an entry is ready when Termux is installed and the permission granted, and the note after a start says what to set if Termux shows an error. The command is `bash -lc` that runs the agent when Termux has it and otherwise prints its install line. Whether each of the four agents runs in Termux was not checked on a device in this sprint. Ollama and the providers come from the engine's own dock rows; Cursor and Antigravity never appear.

## 6. Form factor · MainActivity.form, onConfigurationChanged

`desktop` at 1024 dp wide or more with a mouse, `tablet` at 600 dp, else `phone`, given to the page before it runs and updated on resize without a reload.
