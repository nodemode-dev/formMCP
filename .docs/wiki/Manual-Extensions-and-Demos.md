# Extensions and Demos

Extensions add commands and panels to FormMCP's window and work on FormMCP's own settings. The demos are three prepared copies of the window you can try without touching your own setup.

## Extensions

FormPortal installs extensions made to the Form Extension Contract (API 1); form.ext runs one from a folder while you make it. FormMCP itself never installs anything.

| Where | What |
| --- | --- |
| **Extensions** in the side panel, **Commands** | a menu: one item per command an extension adds (Name: Title), then Extensions Panel, Reload Extensions and Manage in FormPortal |
| The Extensions panel | one row per extension: name, version, where it came from (Catalogue, File, Development), the permissions it asks for, and its state: Ready, Needs Permission, or Refused with the reason. Open shows its panels |
| The first run of a version | FormMCP asks you to allow what it asks for (read and change FormMCP's settings, open files you choose, save files where you choose). Not Now leaves it closed |
| Undo | whatever an extension changes in one go is one step you can undo from the Extensions page |

Extensions can never reach secrets, hooks, tracing, the HTTP server and its token, the safety switches, connecting agents, or profile export and import. The window never reaches the internet, so extensions cannot either. Extensions are not available on Android. [[Extensions]] has the developer side.

## Demos

**Demos** in the side panel lists three demos; on macOS the Help menu has one item per demo. Each opens in its own window: a sandboxed FormMCP in a prepared state with no access to the app's commands, so it never changes your settings, your agents' files, the keychain or any app. Close the window to leave.

| Demo | What it shows |
| --- | --- |
| The window and the Lab | ranking apps for a task with `suggest_app`, running the MCP tools in a console, hiding secrets in results, and saving, importing and exporting profiles |
| Connecting agents | the settings FormMCP writes for Claude Code, Codex, Cursor, Antigravity and Grok Build, HTTP with its token and refusals, and what each agent sees under a profile |
| Safety and activity | secret hiding, hooks, tracing and the file check on a replayable log of agent calls |

The same three open in a browser by double-click from a checkout (`demo/index.html`, `demos/connect/index.html`, `demos/safety/index.html`), with no server or install. An agent can open one with `demo_open`.

The CHANGELOG notes that the demos were not rebuilt for v0.17.0, so they show the window as of v0.16.1 (no agent dock, providers or own titlebar).

## Related

[[User-Manual]] · [[Extensions]]
