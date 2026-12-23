# android HASHOUT_LOG

Living log for the Android shell, v0.18.1. The Kotlin carries no comments; the reasons live here, anchored by file and symbol.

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

v0.17.1: the output goes to `ProcessBuilder.Redirect.to(File("/dev/null"))`. 0.17.0 used `ProcessBuilder.Redirect.DISCARD`, which Java 9 added but Android's own `java.lang` does not have: in `platforms;android-35` `android.jar` (platform-35_r02, SHA-1 checked) `ProcessBuilder.Redirect` declares only `INHERIT` and `PIPE`, so `:app:compileReleaseKotlin` failed and 0.17.0 has no APK. Writing to `/dev/null` is exactly what DISCARD does on Linux. The other `Process` and `ProcessBuilder` calls the shell makes (`waitFor` with a timeout, `destroyForcibly`, `isAlive`, `exitValue`, `Redirect.to`) were checked in the same jar and are there.

## 4. Provider keys · Files.keep, key, forget; MainActivity.keyEnv, withKeys

The keychain crate has no Android store, so keys are AES-GCM sealed with a key that never leaves Android's keystore, in `files/provider-keys.json`. The engine sees a key only in the environment of the one call that needs it (`provider_models`, `assistant_send`), and the window only learns whether one is kept.

## 5. The agent dock on Android · MainActivity.dock, dockStart, steps

C3 and C5's Termux bridge: `Termux.kt` is the sprint's shared file (`/home/claude/sprint/shared/Termux.kt`), copied unchanged except its package line. The dock asks Termux through `com.termux.RUN_COMMAND` which of `claude`, `codex`, `opencode` and `grok` are on its PATH and lists only those; with no Termux, no permission or no `allow-external-apps`, Termux does not answer and the dock shows one Agents in Termux row with the two setup steps instead. `dock` waits for the answer on a worker thread (at most 10 s). Starting an agent is `Termux.start`. Ollama and the providers come from the engine's own dock rows; Cursor and Antigravity never appear.

## 6. Engine discovery (C9) · EngineProvider; EngineService (publish, clear); MainActivity.withEngines, packageOf

`EngineProvider.kt` is the sprint's shared file, copied unchanged except its package line: a provider at `<applicationId>.engine`, exported, that answers only callers signed with the same key (it checks the caller's signature itself; the earlier custom permission is gone, as two apps defining one permission fail to install), and `<queries>` for launcher apps so the other Form apps are visible. FormMCP publishes its own `serve` address, HTTP token and `/mcp` only once the `serve` process is alive, and calls `clear()` when the service stops, when `serve` fails to start and when it exits on its own, so the provider never answers for a dead engine. On each snapshot it asks every installed app of its family list, by `suite.android.package` (formadaptor 0.5.1) or else `ai.nodemode.<id>`. An answering app's row shows its engine address; the key never reaches the window. An app that does not answer and is signed with another key (`sameSigner`) is named in the status line as such; otherwise its engine is not running.

## 7. Form factor · MainActivity.form, onConfigurationChanged

`desktop` at 1024 dp wide or more with a mouse, `tablet` at 600 dp, else `phone`, given to the page before it runs and updated on resize without a reload.
