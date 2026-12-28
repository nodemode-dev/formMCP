# Connecting Agents

An agent reaches the Form apps once FormMCP is in its MCP settings. The agent cards at the top of the window write that setting for you; the HTTP bar lets an agent connect by address instead. Either way, each agent starts or calls its own FormMCP; the window does not have to stay open.

## The agent cards

There is one card each for Claude Code, Codex, Cursor, Antigravity and Grok Build.

| State | Meaning | What to do |
| --- | --- | --- |
| Connected | the agent's settings start this FormMCP | nothing; Disconnect takes it out |
| Not connected | the agent is installed but FormMCP is not in its settings | Connect |
| Not found | the agent's entry starts a FormMCP that was moved, deleted, or sat on a disk no longer attached; the card shows the path | Connect, which writes this copy in its place |
| Another server uses the name | a server named formmcp that FormMCP did not write is already there | FormMCP leaves it alone; remove it in the agent's settings, then Connect |
| Could not be read | Claude Code has a server named formmcp, but its answer about it is in words FormMCP does not know | FormMCP leaves it as it is; `claude mcp get formmcp` shows it |
| Not installed | the agent program is not on this computer | the Claude Code card gives its install line; or install from the Agents panel |

Connect copies the agent's settings file to a backup (`<name>.bak-<time>`) before it changes it, changes only FormMCP's entry, and refuses to touch a file that is not valid (TOML with errors, JSON with comments or trailing commas), saying why.

| Agent | What Connect writes |
| --- | --- |
| Claude Code | a user-scope server, as `claude mcp add --scope user formmcp` does |
| Codex | the formmcp server in `~/.codex/config.toml` |
| Cursor | the formmcp server in `~/.cursor/mcp.json` |
| Antigravity | the formmcp server in `~/.gemini/config/mcp_config.json` |
| Grok Build | the formmcp server in `~/.grok/config.toml` |

On macOS, FormMCP will not connect an agent while it runs from a disk image (a mounted `.dmg`): the agent could not start it once the image is ejected. Drag FormMCP to Applications, open it from there, and press Connect again.

From a terminal: `formmcp-cli agents install`, `agents status`, `agents remove` (in a checkout, `./formmcp cli agents install`).

## HTTP

For an agent that connects by address, or one that cannot start a program:

1. In the HTTP bar, press **Start**. The state reads the address, 127.0.0.1:5625, on this computer only.
2. **Copy setup** copies the address and the header with the access token, and a ready Claude Code line.
3. Paste it into the agent's MCP settings.
4. **New token** makes a new access token; agents set up with the old one must be given the new one.
5. **Stop** ends HTTP; app servers started over HTTP stop with it.

Every request needs the token, and the server answers only this computer. Refused requests show in the activity with the reason. Agents menu, Start or Stop HTTP does the same as the button.

## How an agent is recognised

FormMCP knows which agent a session belongs to from the name the agent sends when it starts (Claude Code sends claude-code), or from `--client <name>` on `formmcp mcp`, or `?client=<name>` on the HTTP address. Anything else counts as Other agents, whose switches you set under Apps for, Other agents. Antigravity's own session name has not been seen yet, so an Antigravity session may count as Other agents until it is.

## Related

[[User-Manual]] · [[Manual-Apps-and-Tools]] · [[Agents-and-MCP]]
