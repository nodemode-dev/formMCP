# Profiles and Safety

Profiles keep a setup under a name so you can give it to any agent or share it. Safety keeps secrets out of your agents' sight and out of plain files, checks installed apps before they start, and lets your own scripts allow or refuse each call. The activity shows what agents did, never what they sent.

## Profiles

Open **Profiles** in the side panel (or File, Profiles).

A profile is a name for a set of apps off, tools off and start policies. Used for an agent, it only turns more off; it never turns anything back on. Its start policies replace the apps' own.

| Control | What it does |
| --- | --- |
| Profile name, Save (agent)'s settings | saves what the agent chosen in Apps for has now, under the name (1 to 40 letters, digits, spaces, hyphens and underscores) |
| Profile (in Apps, above the cards) | the profile the chosen agent uses, or None |
| Import | reads a profile file (JSON, up to 256 KB); apps or policies this FormMCP does not know are dropped and named |
| Export (on a profile) | writes formmcp-profile-(name).json to your Downloads folder, never over an existing file |
| Delete (on a profile) | removes it |

### Steps: the same setup for two agents

1. Apps for: Claude Code. Set the switches.
2. Profiles: type a name, Save Claude Code's settings.
3. Apps for: Codex. Profile: choose the name.

## Safety

Open **Safety** in the side panel (or File, Safety). Everything here applies to every agent from its next request.

| Section | What it does |
| --- | --- |
| Secrets | choose the app, type the variable name (for example FORMMD_MCP_TOKEN) and the value, then **Keep**. The value goes into the system keychain (Keychain on macOS, Credential Manager on Windows, the Secret Service on Linux); only the name is in FormMCP's settings. The app's server gets it as that environment variable when FormMCP starts it. Remove takes it out |
| Protect: Hide secrets in results | replaces known secrets and token-shaped text in what apps send back, before an agent sees it. A secret you keep here is known once the app it belongs to has started. On by default. The activity log is always cleaned |
| Protect: Check installed apps' files before they start | before starting an app FormPortal installed, compares its files with FormPortal's record (FormPortal 0.46.0 and later) or with what FormMCP recorded the first time it started that version. A changed install is refused, with the new, changed and gone files named. On by default |
| Hooks | a Before command run before each app tool call, resource read or prompt, which can refuse it; an After command run after each call with the outcome |
| Tracing | an OpenTelemetry collector address (for example http://127.0.0.1:4318); empty for off. Sends names and outcomes, never arguments |
| The recorded files list | each installed app's recorded files, with **Record again** to accept the files as they are now (only without FormPortal's record) |

Names that change how programs run (PATH and the like) are refused as secret names. Where there is no keychain (on Linux, no Secret Service running), the value is kept in an encrypted file only you can read. If a kept value cannot be read at all, the app is not started and the agent is told why.

### Steps: refuse every call to one app's tool from a script

1. Write a small program that reads the call as JSON and prints `{"decision":"deny","reason":"..."}` for that tool.
2. Safety, Hooks, Before: the command that runs it. Save. Use a program's name, like `python3`, or its full path, and put quotes around a path that holds a space. A program that is not on this computer is refused, and the hook you had stays.
3. A hook that cannot start, prints something that is not JSON, or takes longer than 10 seconds refuses the call, so test it first.

## Activity

The Activity list (View, Activity) shows, as they happen: sessions starting (which agent, stdio or HTTP), HTTP starting, stopping and refusing, each tool call (FormMCP's tool, the app and its tool, whether it worked, how long it took, how many secrets were hidden), each app start (route, tool count, the file check), and each hook's decision. Arguments and results are never recorded. Agents, Agent Activity and Setup jumps there.

## On Android

App secrets, hooks, tracing, profile import and export, and the file check say "Not available on Android".

## Related

[[User-Manual]] · [[Manual-Apps-and-Tools]] · [[Agents-and-MCP]]
