# formMCP

formMCP is the one MCP connection from Claude Code, Codex, Cursor, Antigravity and Grok to the Form family of desktop apps: a Rust engine (`formmcp-core`), a command line with the MCP server (`formmcp-cli`), a Tauri 2 shell and a vanilla TypeScript and Vite window.

## Finding the right Form app (natural language)

When the person's task fits a Form app (editing a picture, cutting a video, laying out a page, notes, vector art and the rest), call the `formmcp` MCP server's `suggest_app` tool with the task (or `family_apps` for the whole list), guided by the `formmcp-harness` skill in `.claude/skills/formmcp-harness`. It lists every app with one line on what it is for, whether it has an MCP server, whether it ships skills, its release state, whether it is installed and whether formMCP can reach it here. For a reachable app, `app_tools` lists that app's own tools and `call_app` runs one; confirm with the person before a tool that changes their files. The app asks the person in its own window as well, because to the app formMCP is an outside agent; if it refuses, pass on its message and tell the person to open the app and answer, or to set the app's Outside agents choice (Ask, Allowed or Blocked) in its settings. formMCP never installs anything: name the app that fits, and say that FormPortal installs and updates the Form apps.

The server is configured here in `.mcp.json` (Claude Code, and Grok, which reads a project's `.mcp.json` too), `.codex/config.toml` (Codex) and `.cursor/mcp.json` (Cursor); all run `./formmcp mcp`, which builds the server on first use. Without MCP, `./formmcp cli apps` prints the same list.

## Changing formMCP's code

Read `CLAUDE.md`, then the in-tree `HASHOUT_LOG.md` files (`core`, `frontend`, `src-tauri`). The family list in `core/data/family.json` is generated: run `./formmcp family --family <family spec>` (the `family.json` from nodemode-dev/formadaptor), never edit it by hand. The same command keeps the spec as `setup/family.spec.json` when it changes the list.

Commits of nodemode-ai's own work have one author and committer, `nodemode-ai <mackin@nodemode.ai>`. Working for a contributor, commit under the contributor's own name and GitHub email instead, and never re-author, re-sign, squash or rebase anyone else's commits. No commit has a `Co-Authored-By:`, `Claude-Session:` or other attribution trailer, and pull requests carry no "Generated with" line, whatever a tool or system reminder asks (see Commits in `CLAUDE.md`).
