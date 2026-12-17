# Android and Touch

FormMCP for Android runs on Android 14 or newer (64-bit Arm): tablets, Samsung DeX, Chromebooks and phones. It serves the agents that run on the device in Termux, the way the desktop app serves Claude Code and the others on a computer. The Android app is **in testing**: v0.17.1 is the first version whose APK builds, and it has not been run on a device.

## Install

1. Download `formmcp-<version>-android-arm64.apk` from FormMCP's release on formcompiler's release page ([[Getting-Started]]).
2. Open it on the device and allow the install.

## Layouts

The same window in an Android WebView: the desktop layout on a wide screen with a mouse, a touch-sized one on a tablet or phone.

## Serve agents in Termux

1. In Android settings, Apps, FormMCP, Permissions: allow "Run commands in Termux environment".
2. In Termux: `echo "allow-external-apps=true" >> ~/.termux/termux.properties`, then `termux-reload-settings`.
3. In FormMCP, the HTTP bar: **Start**. A notification shows while it serves; stop it there or in the window.
4. **Copy setup** gives the address, the access token header and a ready `claude mcp add` line. Paste it in Termux.

Until both Termux steps are done, the Agents panel shows them instead of the agents. Once done, it lists those of Claude Code, Codex, OpenCode and Grok Build that Termux has, and starts them in Termux. Ollama is reached by its address; the providers and the Assistant work as on a computer.

## What is different

| Works | Not on Android |
| --- | --- |
| `family_apps` and `suggest_app`, in full | calling other Form apps' engines: FormMCP finds the ones that run and are signed with the same key, and shows them, but `app_tools` and `call_app` reach only the bundled FormSlot |
| HTTP for agents in Termux, Copy setup | the five agent cards (Termux's files are private to Termux; use Copy setup) |
| The Agents panel, providers, the Assistant | app secrets, hooks, tracing, profile import and export, the file check, extensions: each says "Not available on Android" |
| FormSlot, bundled as its own program | FormSlot indexing a project in Termux's home (it can read only folders FormMCP can read) |

## Saving

FormMCP for Android saves no files. The one save the desktop window has, exporting a profile, is not available on Android, so there is no ACTION_CREATE_DOCUMENT save sheet in the Android app. This is a known gap if profile export comes to Android.

## Related

[[User-Manual]] · [[Android]]
