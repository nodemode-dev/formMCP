# Window

The window is `frontend/`: vanilla TypeScript built with Vite, with zero runtime dependencies. It is built once from the family list and the engine's snapshot, painted complete in its first frame, and changed in place afterwards. In a plain browser it shows the family list only; its live panels need the desktop shell (or the Android app).

## Layout

| Path | What lives there |
| --- | --- |
| `frontend/index.html` | the side panel and every page's markup (`data-page`): Start, Apps, Clients with the HTTP bar, Profiles, Safety, Activity, Extensions, Demos, Agents (the dock), Assistant, About and licences; and Preferences |
| `frontend/src/home.ts`, `frontend/src/styles/home.css` | the side panel (`showPage`, its width and hiding), the Start page, Check the apps |
| `frontend/src/main.ts` | building the list and the cards from the snapshot, the switches, start selects, tools panels, profiles, safety, the activity log, HTTP |
| `frontend/src/commands.ts` | the one command list: id, label, menu, shortcut, enabled, whether the Assistant may run it; `mountShortcuts` |
| `frontend/src/menus.ts` | the File, Edit, View, Window and Help commands; the Linux titlebar setting |
| `frontend/src/titlebar.ts` | FormMCP's own titlebar and menu bar on Linux and Windows; sending the menus to macOS |
| `frontend/src/dock.ts` | the Agents panel and the Agents menu's Start rows |
| `frontend/src/providers.ts` | Settings, Provider, and the Assistant panel |
| `frontend/src/settings.ts`, `frontend/src/family-themes.ts`, `frontend/src/ui-scale.ts` | Settings, the 26 themes and the accent, interface size |
| `frontend/src/browser-menu.ts` | hides the browser's own right-click menu everywhere but in text fields |
| `frontend/src/desktop-entry.ts`, `frontend/src/notices.ts`, `frontend/src/demos.ts` | the AppImage's menu entry, About and licences, the Demos list |
| `frontend/src/platform.ts` | which system, the `invoke` bridge, `engineCall` |
| `frontend/src/ext/extensions.ts`, `frontend/src/ext/host-bridge.ts` | the extension host: the menu, the panel, sandboxed frames, consent |
| `frontend/src/styles/tokens.css`, `frontend/src/styles/layers.css`, `frontend/src/styles/app.css` | colours, spaces and radii; every `z-index`; the rest |
| `frontend/demos-bundle.ts`, `frontend/vite.demo.config.ts`, `frontend/extensions-dev.ts` | building the demos; serving development extensions in a browser |

## How it works

The body stays hidden (`html.booting`) until `main.ts` has created every row and filled the counts; then the class is removed, so the first frame is the final layout. Filters toggle `hidden` on existing rows and rewrite one count line. Menus, the Assistant and shortcuts all read the same command list, so a new action is one entry there. On macOS the list is sent to the shell for the global menu and in-window shortcuts are left to it.

## The contract

1. Nothing is rebuilt to change one thing; toggle attributes and text in place.
2. Every colour, space and radius comes from `tokens.css`, every `z-index` from `layers.css`.
3. A new action is a command in the list with an id, a label and a menu; set `assistant: false` on anything the Assistant must not run (editing, window buttons, Quit).
4. The window never reaches the internet.
5. Window commands call the engine; the window keeps no state an agent's server would need.

## Gotchas

- In a browser without the shell, every live panel is disabled and the cards read "Not known here".
- `npm run build:demo` builds the demos; the three demos were not rebuilt for v0.17.0.

## Related

[[Architecture]] · [[Desktop-Shell]] · [[Manual-Settings-and-Keys]]
