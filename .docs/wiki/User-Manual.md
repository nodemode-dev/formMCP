# User Manual

This is the FormMCP user manual: what the window does and how to use it, written for the person setting up their agents rather than for a developer. FormMCP gives Claude Code, Codex, Cursor, Antigravity and Grok Build one connection to every Form app. The window is where you decide what each agent may use, connect the agents, keep secrets, and watch what they do. You do not need the window open for agents to work: each agent starts its own FormMCP server in the background.

These pages are checked against the window's markup (`frontend/index.html`), its command list (`frontend/src/menus.ts`, `frontend/src/dock.ts`, `frontend/src/providers.ts`) and its scripts at v0.17.1.

## The window

| Part | Where | What it is for |
| --- | --- | --- |
| Titlebar | the top | on Linux and Windows: FormMCP's icon, the menus, the title and the window buttons. On macOS the menus are in the menu bar at the top of the screen |
| Side panel | the left | one row per page below, then Agents, and at the foot About and licences, Local only and Preferences. Drag its edge to resize it (180 to 420 px, double-click for the usual width); the arrow on the edge hides it and brings it back. In a narrow window the pages are a row at the top |
| Start | the first page | Connect an agent, the apps found on this computer, and what needs attention. **Check the apps** starts each installed app's MCP server once and says which ones do not answer, and why |
| Apps | a page | one card per Form app ([[Manual-Apps-and-Tools]]). The row above the cards has All or MCP server, Apps for (which agent you are setting up) and Profile |
| Clients | a page | Claude Code, Codex, Cursor, Antigravity and Grok Build, each with its state and Connect or Disconnect, and the HTTP bar: Start or Stop, Copy setup, New token ([[Manual-Connecting-Agents]]) |
| Profiles, Safety | pages | [[Manual-Profiles-and-Safety]] |
| Activity | a page | sessions, tool calls and app starts as they happen |
| Extensions, Demos | pages | extensions, and the three demos, each in a sandboxed window ([[Manual-Extensions-and-Demos]]) |
| Agents, Assistant (when on) | pages | starting agent programs, and the Assistant ([[Manual-Agent-Dock-and-Assistant]]) |
| Status line | the bottom | the last thing FormMCP did, where the list came from, and the version |

## The menus

| Menu | Rows |
| --- | --- |
| File | Preferences (Ctrl+,), Profiles, Safety, Open FormPortal, Quit (Ctrl+Q; on macOS the app menu has it) |
| Edit | Undo, Redo, Cut, Copy, Paste, Select All (in text fields) |
| View | Start, Clients, Show Every App, Show Apps with an MCP Server, Zoom In (Ctrl+=), Zoom Out (Ctrl+-), Actual Size (Ctrl+0), Activity, Show or Hide the Side Panel |
| Agents | Start Claude Code, Start Codex, Start OpenCode, Start Grok Build, Start Cursor, Start Antigravity, Start Ollama, Language model providers, Check the Apps, Start or Stop HTTP, Open Terminal (Open Termux on Android), Agent Activity and Setup, Assistant (when on) |
| Window | Minimise, Maximise or Restore (Zoom on macOS), Close Window |
| Help | Demo: The window and the Lab, Demo: Connecting agents, Demo: Safety and activity, About and Licences |

A Start row is available only when that program is on this computer. On a Mac read Cmd for Ctrl.

## Pages of this manual

- [[Manual-Apps-and-Tools]]: the app list, what each agent sees, single tools, start policies
- [[Manual-Connecting-Agents]]: the agent cards, HTTP and its token
- [[Manual-Profiles-and-Safety]]: profiles, secrets, the file check, hooks, tracing, the activity
- [[Manual-Agent-Dock-and-Assistant]]: starting agent programs, providers, the Assistant
- [[Manual-Extensions-and-Demos]]: extensions and the demos
- [[Manual-Settings-and-Keys]]: Preferences, the titlebar, shortcuts
- [[Manual-Android-and-Touch]]: FormMCP on Android

## Common tasks

**Connect Claude Code**
1. Open FormMCP (installed, from Applications or your app menu, not from a mounted disk image on macOS).
2. Clients: press Connect on the Claude Code card. It reads Connected.
3. Start Claude Code. Ask it what Form apps there are; it calls `family_apps`.

**Keep an app away from one agent**
1. Apps, Apps for: choose the agent (for example Codex).
2. On the app's card, turn its On for Codex switch off. From the agent's next request the app is gone from its list.

**Turn off one tool of an app**
1. On the app's card, Tools, Load tools (it starts the app once to read its tools).
2. Turn single tools on or off. A tool turned off here is off for every agent; to turn tools off for one agent only, save a profile for it ([[Manual-Profiles-and-Safety]]).

**Give an app a secret**
1. Safety, Secrets: choose the app, type the variable name (for example FORMMD_MCP_TOKEN) and the value.
2. Keep. The value goes into the system keychain, or an encrypted file where there is none; only the name stays in FormMCP's settings.

**Let an agent connect by address**
1. Start HTTP on the Start page, or Clients, HTTP, Start.
2. Copy setup and paste it into the agent's MCP settings.

## The desktop app and a browser

The window opened in a plain browser (`npm run dev` in `frontend/`) shows the family list only; its live panels need the desktop shell. The installed app also answers `formmcp mcp` with no window, which is how agents start it.

## When something goes wrong

- An agent card says Not found with a path: the program the agent's entry starts was moved or deleted. Press Connect again.
- Another server uses the name: a server named `formmcp` that FormMCP did not write is in that agent's file. FormMCP leaves it alone; remove it by hand, then Connect.
- An app is refused to start: the file check found changed files ([[Manual-Profiles-and-Safety]]).

More, for developers, on [[Troubleshooting]].
