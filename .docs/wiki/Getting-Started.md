# Getting Started

## The desktop app

Download FormMCP from formai.tools (https://formai.tools/get/formmcp/macos, and the same address ending in windows or linux), or from the FormMCP releases on formcompiler's release page (https://github.com/nodemode-dev/formcompiler/releases?q=formMCP-v). formcompiler builds macOS (Apple silicon and Intel), Windows x64 and Linux x64 (deb, rpm and AppImage). FormMCP does not update itself: FormPortal keeps it up to date, or download the new version.

## The Android APK

`formmcp-<version>-android-arm64.apk` is attached to the same release; v0.17.1 is the first that builds (v0.17.0's Android build failed). It needs **Android 14 or later on 64-bit Arm**. It is in testing and has not been run on a device; see [[Android]].

## Requirements

- Rust (stable) for the engine, the command line and the shell.
- Node 20.19 or newer for the window.
- On Linux, libdbus and pkg-config (`libdbus-1-dev pkg-config` on Debian or Ubuntu) for the system keychain, and WebKitGTK 4.1 and its build packages for the window (the installer names them). The MCP server and the command line need only libdbus. Keeping a secret also needs a running, unlocked Secret Service (GNOME Keyring or KWallet), which desktops have.

## From source

```bash
./formmcp_oc_install      # checks the tools, installs the window's packages, fetches the crates
./formmcp                 # the window: Vite on localhost:5620 and the Tauri shell
./formmcp mcp             # the MCP server on stdio (built on first use)
./formmcp cli apps        # the family list as JSON; --mcp-only for the apps with a server
./formmcp cli app formvis # one app
./formmcp cli reach       # how each app's server would be started on this computer
```

To build the desktop app and its installers on your own machine: `./build_app` (macOS and Linux; `--no-install`, `--install`, `--open`, `--clean`, `--bundles deb,rpm,appimage`; the log is `build_app.log`) or `build_app.bat` on Windows. formcompiler runs the same scripts for releases.

Keep Form app checkouts beside this one (for example `~/code/formMCP` and `~/code/formvis`) and `./formmcp` finds them; `FORMMCP_DEV_ROOTS` names other folders. See [[Agents-and-MCP]] for every route and setting.

The launcher's other commands: `./formmcp family` runs the family list generator ([[Architecture]]); every other word after `./formmcp cli` goes to `formmcp-cli` (`apps`, `app`, `reach`, `suggest`, `catalog`, `for`, `tool`, `start`, `profile`, `tools`, `agents`, `extensions`, `engine`, `http`, `serve`, `verify`, `secret`, `hook`, `telemetry`). In `frontend/`, `npm run dev`, `npm run build`, `npm run typecheck` and `npm run build:demo` work on the window alone.

On Windows: `formmcp_oc_install.bat`, then `formmcp.bat`, `formmcp.bat mcp`, `formmcp.bat cli apps`.

## Refreshing the family list

The list is generated from the family spec, the `family.json` that nodemode-dev/formadaptor publishes on its `spec` branch (public apps only; nothing is fetched by the generator):

```bash
./formmcp family --family PATH          # writes core/data/family.json; keeps the spec when the list changed
./formmcp family --family PATH --check  # writes nothing; exits 1 and names the file while it drifts
```

The file names the registry's repository as its `source` (the window's footer and `family_apps` show it) and carries no registry version, so a new registry release that changes no public app leaves it as it is. When a spec changes the list, the generator also copies that spec to `setup/family.spec.json`, beside itself, and that copy records the registry version the list came from; a spec that differs only in what the list does not use (the registry version, the generation time, a licence, an app that is not public) changes nothing, so no commit is needed for it. CI runs `--check` against the kept copy and fetches nothing.

## Ports

| Port | Service |
| --- | --- |
| 5620 | Vite dev server (localhost only) |
| 5621 | Vite preview (localhost only) |
| 5625 | MCP over HTTP on 127.0.0.1, while the window's HTTP is on or `formmcp serve` runs (`FORMMCP_HTTP_PORT` moves it) |

The MCP server uses stdio, no port. Over HTTP (`./formmcp cli serve`, or Start in the window) it listens on 127.0.0.1:5625 only and needs the access token from `./formmcp cli http token`; [[Agents-and-MCP]] has the rules.

## Environment

| Variable | Purpose |
| --- | --- |
| `FORMMCP_DEV_ROOTS` | folders holding Form app checkouts (empty turns the search off) |
| `FORMMCP_HOME` | where settings, the activity log and the access token are kept |
| `FORMMCP_CATALOG` | a catalogue address to read instead of the public store |
| `FORMMCP_HTTP_PORT` | the HTTP port |
| `FORMMCP_CLAUDE_BIN` | where the `claude` program is, when it is not found |
| `FORMPORTAL_ROOT`, `FORMPORTAL_BIN` | FormPortal's folder and program |
| `FORMMCP_BUNDLED_WAYLAND` | `1` keeps the AppImage's own Wayland libraries |

## Related

[[Architecture]] · [[Development-Workflow]] · [[Troubleshooting]]
