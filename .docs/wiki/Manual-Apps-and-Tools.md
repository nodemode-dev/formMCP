# Apps and Tools

**Apps** in the side panel is the Form family as your agents see it: one card per app. Above it, the filter row chooses which agent you are setting up and which apps show. Every change here applies from that agent's next request; nothing needs a restart.

## The filter row

| Control | What it does |
| --- | --- |
| Apps for | the agent the switches below apply to: Claude Code, Codex, Cursor, Antigravity, Grok Build, or Other agents |
| Profile | the profile that agent uses (None, or one you saved) ([[Manual-Profiles-and-Safety]]) |
| All, MCP server | show every app, or only apps with an MCP server (also View, Show Every App and Show Apps with an MCP Server) |
| The count | how many apps show, how many are installed, how many are reachable here, and whether FormPortal was found |

## An app's card

| Part | What it shows or does |
| --- | --- |
| Name, kind and summary | what the app is for, in one line, the same line agents read |
| Release state | Live, Public or Coming |
| Installed | Installed with its version, or Not installed; FormMCP never installs anything, FormPortal does |
| MCP server | whether the app has one, and how FormMCP would start it here (a checkout beside this one, or through FormPortal) |
| On for (agent) | offers the app to the agent chosen in Apps for, or not. An app turned off is left out of that agent's lists and refused with the reason |
| Always show tools | puts this app's tools straight into the agent's tool list, named `<app>__<tool>`, instead of waiting for `app_tools` |
| When (app)'s server starts | Start on demand (the default: the first time an agent needs it, stopped after 10 idle minutes), Start with the session (in the background as a session starts, so the first call does not wait), or Keep running (until the session ends; over HTTP, until HTTP stops) |
| Tools | Load tools starts the app once to read its tools; then Turn single tools on or off. A tool turned off here is off for every agent (left out of `app_tools`, refused by `call_app`) |

## Steps: give an agent only what it needs

1. Apps for: choose the agent.
2. MCP server, to see only apps an agent can call.
3. Turn On for off on every app the agent should not see.
4. For an app no agent should fully use, Tools, Load tools, and turn the unwanted tools off (this applies to every agent).
5. To keep this setup under a name, or to turn tools off for one agent only, use a profile: Profiles, Save (agent)'s settings ([[Manual-Profiles-and-Safety]]).

## Steps: make a slow app ready before the first call

1. On the app's card, set When (app)'s server starts to Start with the session.
2. The next time an agent's session starts, FormMCP starts the app in the background.

## What agents see

FormMCP gives agents eleven tools of its own: `family_apps` (the list), `suggest_app` (the app that fits a task, with the next step), `app_tools` and `call_app` (one app's tools, and calling one), `app_resources`, `read_app_resource`, `app_prompts` and `get_app_prompt` (an app's resources and prompts), `extensions_list` and `extension_command` (FormMCP's extensions), and `demo_open` (the demos). The list stays short whatever the number of apps.

Where the list comes from: the signed family catalogue when it can be reached, else the list built into FormMCP. The footer says which.

## Related

[[User-Manual]] · [[Manual-Connecting-Agents]] · [[Agents-and-MCP]]
