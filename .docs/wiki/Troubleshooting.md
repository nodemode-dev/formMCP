# Troubleshooting

Real failure modes, taken from `CHANGELOG.md`, `BUILD_NOTES.md`, the `HASHOUT_LOG.md` files and the wiki's own pages, each with its fix. `./formmcp cli settings` shows FormMCP's settings file and any error reading it; `./formmcp cli reach` shows how each app would be started here.

## Connecting agents

| Symptom | Cause | Fix |
| --- | --- | --- |
| A card says Not found with a path | the program the agent's entry starts was moved, deleted, or on a disk no longer attached | press Connect, which writes this copy in its place |
| A card says Another server uses the name | a server named formmcp that FormMCP did not write is in the agent's settings | FormMCP leaves it alone; remove it by hand, then Connect |
| Connect refuses on macOS | FormMCP runs from a mounted disk image or a temporary copy | drag FormMCP to Applications, open it from there, Connect again |
| Connect refuses to change a settings file | the file is not valid TOML, or the JSON has comments or trailing commas | fix the file by hand; FormMCP never rewrites one it cannot read |
| Windows: Claude Code would not start from FormMCP | `claude.cmd` would pass unchecked words to the command interpreter, which FormMCP refuses | set `FORMMCP_CLAUDE_BIN` to `claude.exe` (fixed handling in v0.16.0) |
| Antigravity's calls show under Other agents | Antigravity's session name has not been seen yet | set its switches under Other agents for now, or start it with `--client antigravity` |

## Apps and calls

| Symptom | Cause | Fix |
| --- | --- | --- |
| An app is refused to start with files named | the file check found new, changed or gone files in the install | reinstall through FormPortal; or, without FormPortal 0.46.0's record, Safety, Record again (`./formmcp cli verify --trust <id>`) if you trust the change |
| An app installed into a custom folder is refused as outside FormPortal's apps folder | before v0.17.0 FormMCP looked only in FormPortal's default folder | update to v0.17.0 or later; the message names the folder it checked |
| An app is not started and the agent is told the keychain cannot be read | the secret was kept in the keychain and, on Linux, no Secret Service is running now | start GNOME Keyring or KWallet and unlock it, or keep the secret again: from v0.18.0 it then goes into an encrypted file |
| An app does not start, or an agent sees none of its tools | the app is missing files, or its release names no program to start | `./formmcp cli doctor` starts every installed app's server and gives FormPortal's reason for each that fails; `formportal cli mcp-check <app>` checks one |
| A call is refused by a hook | the before hook denied it, could not start, printed something that is not JSON, or took longer than 10 seconds | fix the hook, or raise `FORMMCP_HOOK_TIMEOUT`; Activity shows the decision |
| A changing call comes back refused, or waits | the app itself asks its person before an outside agent changes anything; to the app, FormMCP is an outside agent | answer in the app's window, or set its Outside agents choice there |
| No app starts at all and settings show an error | the settings file cannot be read; FormMCP keeps its last good settings and starts nothing until it is fixed | fix `settings.json` (`./formmcp cli settings` names it) |
| An app takes long to answer the first call | it starts on demand | set Start with the session on its card |
| Over HTTP, agents get 401 | the token was rotated | Copy setup again and give the agent the new token |

## The window and the desktop app

| Symptom | Cause | Fix |
| --- | --- | --- |
| The window shows only the list, every panel disabled | it runs in a plain browser | open the desktop app, or `./formmcp` from a checkout |
| Linux AppImage crashed at start on Wayland | its own Wayland libraries were older than the system's | fixed in v0.16.0; `FORMMCP_BUNDLED_WAYLAND=1` keeps the bundled ones |
| The Extensions menu ran past the window's bottom | before v0.15.0 | update |
| `./formmcp` says "Run ./formmcp_oc_install first" | the window's packages are missing | run `./formmcp_oc_install` |

## Building

| Symptom | Cause | Fix |
| --- | --- | --- |
| Windows release stopped with "hash mismatch of downloaded file" | a tool Tauri downloads for the installer arrived damaged | since v0.15.1 the build tries once more; run it again |
| Android build failed in `:app:compileReleaseKotlin` | `ProcessBuilder.Redirect.DISCARD` does not exist on Android | fixed in v0.17.1 |
| CI fails at the family list check | `core/data/family.json` drifted from `setup/family.spec.json` | run `./formmcp family --family PATH` with the newest spec and commit both files |
| CI fails at `setup/notices.py --check` | a dependency changed without its notice | add the `NOTICE.md` row and regenerate the notices |
| Linux build fails for the keychain | `libdbus-1-dev` and `pkg-config` are missing | install them; the window also needs WebKitGTK 4.1 |

## Android

| Symptom | Cause | Fix |
| --- | --- | --- |
| The Agents panel shows two steps instead of agents | Termux's permission or property is missing | allow "Run commands in Termux environment" and add `allow-external-apps=true` to `~/.termux/termux.properties`, then `termux-reload-settings` |
| `app_tools` cannot reach an installed Form app | on Android, other apps' engines are found but not yet called | known gap; only the bundled FormSlot is reachable |
| "Not available on Android" | secrets, hooks, tracing, profile import and export, the file check and extensions are desktop parts | use the desktop app |

## Related

[[Getting-Started]] · [[Agents-and-MCP]] · [[Android]]
