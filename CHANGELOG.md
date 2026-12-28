# Changelog

## v0.18.2 · 2026-12-25

A reliability release: keys, apps shared by several agents, and long calls.

### Added

- An agent can stop a call that is running. FormMCP tells the app, and the agent's next request is answered at once. Before, the call ran to its end, for up to 15 minutes, and everything after it waited.
- An agent connected over stdio that asks for progress gets the app's own progress notices while a long call runs.

### Changed

- An app's key is read from the keychain when that app starts, not each time an agent connects, so connecting an agent no longer raises keychain questions.
- FormMCP tells an app to shut down and gives it a moment to save before it is stopped. Before, it was stopped at once.
- FormMCP keeps the three newest backups of each agent's settings file and removes its own older ones.
- `formmcp cli doctor` also checks installed apps that are reached through a checkout.

### Fixed

- A key you replaced while the system keychain was locked is the one that is used, also after the keychain is unlocked. Before, the old key came back.
- Keys saved at the same moment by several FormMCP programs are all kept, and settings you change while the keychain is asking a question stay as you set them.
- A key you removed while the system keychain was locked stays removed after the keychain is unlocked.
- The HTTP access token stays the same when its file cannot be read for a moment. Before, a new one was made and every agent set up with the old one was refused.
- An app that two agents need at the same moment is started once, and an app that is shutting down is not started again beside itself.
- An app is stopped as idle only when every agent that used it leaves it on demand. Before, one agent's setting could stop an app another agent wanted to keep.
- An app that is slow to stop no longer holds up other agents.
- Apps started ahead with a session count as running.
- When an agent quits or ends its session during a call, the app is told to stop. On Windows this works over HTTP only.
- A hook whose program cannot be started is refused when you set it, with the reason, and the hook you had stays. Before, it was saved and every call was refused.
- When an extension waits for your permission and nobody answers, the agent is told so after 25 seconds. Before, it waited five minutes. The question is asked once, however often the agent calls.
- Secrets are also hidden when an app returns them in a field named data or blob.
- Checkouts of FormAT, FormPDF, FormREC and FormVFX are found on Linux.
- Long lists of an app's tools, resources and prompts are no longer cut without a word.
- `suggest_app` gives as many apps as were asked for when some are turned off, and says so when every app that fits is turned off.
- A request over HTTP that is larger than 8 MiB is answered with the reason and the limit.
- The HTTP session that makes way for a new one is the one unused for longest, not the oldest.
- Claude Code is recognised as connected when it words its answer differently. An answer FormMCP cannot read shows as Could not be read, and the entry is left alone.
- Activity keeps every line when several FormMCP programs write at once, and a call the agent stopped reads cancelled.
- From source on Windows, `formmcp.bat` waits for the window's interface server and stops it when the window closes.
- FormDeck is listed once. It was there twice, under its new id formdeck and its old id formslide. What you set for it under the old id still applies: off for an agent, tools off, when it starts, and your profiles.

FormMCP's own ports are unchanged (the window on 5620, HTTP on 5625). The three demos are not rebuilt for this version.

## v0.18.1 · 2026-12-23

A small fix release.

### Fixed

- Right-clicking the window no longer opens the browser's menu (Back, Refresh, Save as, Print), in the main window, inside an extension's panel, on the opening screen and in the demo windows. Text fields keep Cut, Copy and Paste, and a right-click menu that an extension brings itself still opens.

## v0.18.0 · 2026-12-21

FormMCP says why an app does not start, and can check them all at once.

### Added

- A home page. FormMCP opens on Start: connect an agent, the Form apps on this computer, and what needs attention. Check the apps starts each installed app's MCP server once and says which ones do not answer, and why. Each section has its own page in a side panel that you can resize or hide.
- `formmcp cli doctor` starts every installed app's MCP server and lists how many tools each has, which apps say they have a server but name no program to start, and what is wrong with the ones that fail.
- FormMCP starts with `formmcp run mcp`, the same words every Form app uses. The older `formmcp mcp` still works, and `run mcp --check` prints the version and the number of tools.
- The menus work from the keyboard: Alt or F10 reaches the menu bar, Alt with a menu's first letter opens it, and the arrows, Home, End, Enter, Escape and typed letters work inside.

### Changed

- When an app does not start, the message an agent gets gives FormPortal's reason, in FormPortal's words.
- Settings is now called Preferences: a window with two joined panels, the sections on the left and their controls on the right. You can move it, and it remembers where you put it. It opens from the foot of the side panel.
- A long menu stays inside a small window, scrolls, and shows when there is more below.
- Secrets and provider keys can be kept on a Linux system without a keychain: they go into an encrypted file that only you can read, and move to the keychain when there is one.
- Opening Preferences no longer reads your saved keys from the keychain.

FormMCP's own ports are unchanged (the window on 5620, HTTP on 5625). The three demos are not rebuilt for this version.

## v0.17.1 · 2026-12-16

0.17.0's Android app did not build. 0.17.1 carries everything in 0.17.0.

### Fixed

- Android: FormMCP for Android builds. The part that serves agents used a Java feature that Android does not have, so 0.17.0 has no Android download.
- The window's build tool is Vite 8.3.8, which fixes a security advisory about Vite's development server. FormMCP never exposed that server, so nobody was at risk.

## v0.17.0 · 2026-12-14

The Android suite release: FormMCP finds apps in the folder you chose in FormPortal, lists every Form app, gets an agent dock, language model providers and its own titlebar, and runs on Android.

### Added

- FormMCP on Android 14 and newer (64-bit Arm): tablets, Samsung DeX, Chromebooks and phones. It serves agents that run on the device in Termux over local HTTP, in a foreground service with a notification while it is on. Copy setup gives the address, the token header and a ready Claude Code line. FormSlot is bundled as its own program. FormMCP asks every installed Form app whether its engine runs and shows the ones that answer; only apps signed with the same key as FormMCP answer, and the window says so when none do. See `android/README.md` for what differs from the desktop.
- An agent dock: Agents, beside Settings, and the new Agents menu list Claude Code, Codex, OpenCode, Grok Build, Cursor, Antigravity, Ollama and the language model providers. What is installed starts in a new terminal; what is missing is listed under Not found with its install line. Open Terminal and Agent Activity and Setup are there too. On Android the dock lists the agents Termux reports (Claude Code, Codex, OpenCode, Grok Build) and starts them there, and shows the two Termux setup steps until Termux allows it.
- Language model providers in Settings: OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama and LM Studio, or your own OpenAI-compatible address. Pick the model from the provider's list or type it. Keys stay in the system keychain and go only to that provider.
- An assistant panel, off until you turn it on in Settings, that runs FormMCP's own menu commands for you through the chosen model.
- On Linux and Windows FormMCP draws its own titlebar: the icon, the menus (File, Edit, View, Agents, Window, Help), the title and the window buttons, with resizing from every edge and a double click to maximise. On Linux, Settings, Use the desktop's titlebar puts the desktop's bar back and the menus in a row under it. On macOS the menus are in the menu bar at the top of the screen only, built from the same commands.
- Nine apps join the family list: FormAnything, FormAvatar, FormBlocks, FormChem, FormDepth, FormLingo, FormMark, FormShot and FormSocial. FormMCP lists itself too, and says its tools are already in the connection. The list now carries what each app offers on Android, its MCP command, skills, providers, menus and dock when the family spec says so.
- The fifth agent's card and its name in Apps for read Grok Build, the program's own name.
- `formmcp-cli reach` shows each app's apps folder and its recorded install. `formmcp-cli engine` runs one of the window's commands.

### Fixed

- Apps that FormPortal installed into a folder you chose (FormPortal's Preferences, Apps, for all apps or for one) are started again. FormMCP looked only in FormPortal's default folder and refused them as outside FormPortal's apps folder; it now reads FormPortal's choice, and when it does refuse an install, the message names the folder it checked. Every other check on installed apps is unchanged. Closes nodemode-dev/formVFX#57.

FormMCP's own ports are unchanged (the window on 5620, HTTP on 5625). The three demos are not rebuilt for this version.

## v0.16.1 · 2026-12-11

Demos 2 and 3 show Grok, the fifth agent, as demo 1 and the app already do.

- Demo 2, connecting agents: the virtual home has Grok's `~/.grok/config.toml`, with FormMCP's `[mcp_servers.formmcp]` beside another server, and the Agent setup pane shows it, the change Connect or Disconnect would make, and the backup. The window copy has the Grok card and Grok in Apps for, the Activity log has a Grok session, and What each agent sees has a Grok column.
- Demo 3, safety and activity: the recording has two Grok calls and a Grok session; fifteen calls from five agents replay.
- The window's Demos list and the READMEs name the five agents for demo 2. All three demos are rebuilt for this version.

## v0.16.0 · 2026-12-11

The FormAI suite release: Grok joins the agents, Windows starts are safer, and the window gets themes, an interface size and an applications menu entry on Linux.

### Added

- Grok (xAI's Grok Build) is the fifth agent FormMCP connects. Press Connect on the Grok card, or run `formmcp-cli agents install grok`: FormMCP writes its entry to `~/.grok/config.toml` the same careful way it writes Codex's file, keeping every other setting and a backup. Grok has its own switches and profiles in Apps for, and a session whose name holds "grok" counts as Grok. Grok also reads a project's `.mcp.json`, so this repository's serves it as it is.
- 26 themes in a new Settings panel, six of them light, with FORM-DARK and AMOLED Black (true black, menus included). New windows start in FORM-DARK with FormMCP's own accent, a light cyan, and the accent can be changed or put back. Text and marks drawn on the accent turn black or white for contrast. FormMCP saved no look before and followed the system's light or dark setting; it now starts in FORM-DARK for everyone, and a light theme is one pick away in Settings.
- Interface size in Settings: 75, 90, 100, 110, 125 or 150%, or any size from 50 to 200%. Ctrl or Cmd with `+`, `-` and `0` change it, and on macOS the View menu has Zoom In, Zoom Out and Actual Size. The size is kept and applied before the window first shows, with sharp text.
- On Linux, the AppImage adds FormMCP to your applications menu, with its icons, the first time it starts, and keeps the entry pointing at the AppImage. A notice says so and offers Remove; the switch "Add to the applications menu (AppImage)" in Settings turns it off or on at any time. deb and rpm installs keep their own entry.
- About and licences, in the footer, names FormMCP's version.
- A Claude Code card that reads Not installed gives Claude Code's install line for your system. FormMCP knows each agent's official install line and looks for Grok in its install folders.
- Demo 1 shows Grok. All three demos are rebuilt for this version.

### Fixed

- Linux AppImage no longer crashes at start on Wayland desktops; it uses the system's Wayland libraries when present; FORMMCP_BUNDLED_WAYLAND=1 keeps the AppImage's own copies; deb, rpm and Flatpak are not affected.
- On Windows, FormMCP no longer hands unchecked words to the command interpreter when it runs `claude` (npm's `claude.cmd`): it starts the program the shim names directly, gives spaced paths by their short names, and otherwise refuses with the reason and names `FORMMCP_CLAUDE_BIN` to point at `claude.exe`.
- Each agent card keeps its name whole with five cards in the window.

FormMCP's own ports are unchanged (the window on 5620, HTTP on 5625), and the family list states no app ports, so the family's port moves need no change here.

## v0.15.1 · 2026-11-30

A small fix release for Windows. 0.15.0 was never published, so this release also carries everything listed under 0.15.0 below.

- On Windows the build tries once more when it stops. A tool that Tauri downloads to make the setup.exe installer can arrive damaged; the 0.15.0 Windows release stopped with "hash mismatch of downloaded file" for that reason.

## v0.15.0 · 2026-11-30

- The Extensions menu stays inside the window. With many extension commands, or in a short window, it used to run past the bottom edge; it is now at most three quarters of the window tall, never past the bottom, and scrolls the rest. It still opens under its button.
- When the Extensions menu has more commands below, its bottom rows fade out and a small down arrow shows at its bottom. Both go when you reach the last command and come back when you scroll up.
- An agent no longer shows Connected when the program its entry starts has gone, for example after FormMCP was moved or deleted, or the disk it ran from was ejected. The card says Not found with that program's path, and `formmcp-cli agents status` reports `missing` with the path. Press Connect to point the agent at the FormMCP you are running.
- On macOS, FormMCP will not connect an agent while it runs from a disk image: install it first by dragging it to Applications, then open it from there and press Connect. Disconnect still works from a disk image, and running it from an external drive still works.
- FormMCP ships the licence texts of the third-party work it includes, in `THIRD-PARTY-NOTICES.txt` beside the app. A Licences button in the window's footer shows them, and `formmcp-cli notices` prints them.
- A settings file that cannot be read is kept as it is. FormMCP no longer writes defaults over your hooks, profiles, switches and secret names; it keeps its last good settings, starts no app until the file is fixed, and `formmcp settings` shows the error. Secrets are not stored or removed while the file cannot be read.
- Connecting an agent never writes a path that goes away later: an AppImage records the AppImage file itself, and on macOS a temporary copy made on first launch is refused with a note to move the app to Applications.
- An extension command that waits on your consent, or runs longer than ten seconds, is no longer reported to the agent as failed while the window still runs it.
- A development checkout's Windows script is started directly, and a path with a control character or `%` is refused with the reason.
- The family list is updated to the latest Form app releases.
- All three demos are rebuilt for this version.

## v0.14.1 · 2026-11-20

- Demo 2 shows what FormMCP says when only an older Antigravity file is there: its virtual home starts with `~/.gemini/antigravity-cli/mcp_config.json`, the file earlier Antigravity versions used, and no file at `~/.gemini/config/mcp_config.json`. As in the app, the Antigravity card's Connect button tells you the older file was seen and left alone and where FormMCP writes; the Agent setup pane says the same under the file's name. The older file is never changed.
- The README's main picture shows today's window, from the offline demo, with all four agents: Claude Code, Codex, Cursor and Antigravity connected and a log of their sessions and calls. It can be made again with `setup/hero.py`.
- The small preview of the window in the app's Demos panel (demo 1's `mcp-hero.webp`) is made from that new picture, so it also shows four agents; `setup/hero.py` makes it too.
- All three demos are rebuilt for this version.

## v0.14.0 · 2026-11-20

- Demos 2 and 3 show Antigravity as a fourth agent card, in the agent picker and in their agent lists, with the Form family's look and this version. In demo 2, Antigravity's file is set up as FormMCP sets it up (`~/.gemini/config/mcp_config.json`, starting with no file); demo 3's recording has one Antigravity call. All three demos now show four agent programs.
- The README's status says released: FormMCP is built and bundled for macOS, Windows and Linux and has been tested on all three.
- Nobody has yet seen the name the real Antigravity gives when it connects; the demos use the stand-in name "antigravity".

## v0.13.0 · 2026-11-20

- Antigravity is its own choice in the per-agent switches and profiles, beside Claude Code, Codex and Cursor: the window's Apps for picker, `formmcp-cli for antigravity <id> on|off` and `profile save --from antigravity` take it. A session counts as Antigravity when the name it gives when it connects holds "antigravity" in any letter case; every other unknown name still counts as other agents. Nobody has yet seen the name the real Antigravity gives, so until it is seen an Antigravity session may still land under other agents; `--client antigravity` or `?client=antigravity` on the HTTP address sets it by hand.
- The window takes the Form family's look: the surfaces, text, borders, corner radii and shadows of FormVis, in place of the blue-grey it had. The orange accent, the text size and the layout are unchanged. With the system set to light, the window takes FormVis's light colours.
- The four agent cards fit side by side at the window's usual width: "Claude Code" no longer wraps and pushes its state out of the card.
- The offline demo shows Antigravity as a fourth agent card and in the agent picker, and the new look.
- The README's test count is 57, and SECURITY.md names 0.13.x as the supported line.

## v0.12.0 · 2026-11-19

- FormMCP connects to a fourth agent program: Antigravity, Google's `agy`, beside Claude Code, Codex and Cursor. The window has a Connect button for it, and `formmcp-cli agents status`, `install` and `remove` take `antigravity`. FormMCP adds its own entry to `~/.gemini/config/mcp_config.json` and leaves every other server and setting in that file exactly as it was; an entry named `formmcp` that FormMCP did not write is left alone and reported; connecting twice changes nothing. An older `~/.gemini/antigravity-cli/mcp_config.json` is never read or changed, and FormMCP says so when it is the only one there.
- FormMCP finds Claude Code however FormMCP was started. A window opened from the Dock, the Start menu or a desktop launcher could say Claude Code was not installed, because it looked only on the short PATH such a window gets. It now also looks in the folders the usual installers use and on your shell's PATH. `FORMMCP_CLAUDE_BIN` names the program when it is somewhere else, and `FORMMCP_NO_SHELL_PATH` stops FormMCP from asking your shell.
- An Antigravity session is counted under "other agents" in the per-agent switches and profiles for now; those four choices (Claude Code, Codex, Cursor, other agents) are unchanged.
- FormMCP's own tests can reach only a stand-in for Claude Code, never the real program.
- The README, the wiki, the agent pages and the notices name four agent programs. The README's test count is 56, and SECURITY.md names 0.12.x as the supported line.
- Not checked on a real install: nobody has run the real Antigravity against the file FormMCP writes, and this release was not run on Windows or macOS before the build.

- FormMCP's own answers (the family list, a suggestion, an app's tools and the rest) are sent once, as text. Each reply used to carry the same data twice, so an agent now reads about half as much: the family list went from 10319 to 5515 bytes in a test with one app of 41 tools. A new setting, `structured` (off by default; `formmcp-cli structured on` or `off`), adds the second copy back. What an app itself answers is passed on unchanged.
- When an app fails to start, calls to it in the next 60 seconds are answered at once with the same error and the seconds until FormMCP tries again. Before, every call waited out the same failure. Only a failed start is remembered: a refusal for another reason (a failed file check, a missing secret, an app that cannot be reached) is not, so fixing it takes effect at once.
- An app has 120 seconds to start by default; it was 600. `FORMMCP_START_TIMEOUT` and `FORMMCP_CALL_TIMEOUT` still set the limits, and one call may still take 900 seconds.
- Over HTTP, one slow call to an app no longer holds up every session. Other apps and FormMCP's own tools answer at once while it runs; calls to the same app still run one at a time.
- The signed catalogue can mark an app as not released yet, and `suggest_app` then says so instead of telling the person to install it.
- Before and after hooks also run when an agent reads an app's resource or gets one of its prompts, not only when it calls a tool. The event a hook receives now says which call it is (`call`) and names the `tool`, the `uri` or the `prompt`.
- `suggest_app` puts the fitting app first more often. It matches words by their stem, gives rare words more weight, and settles a tie by the kind of app, then by whether it is released. It also knows common video and audio formats (MOV, MP4, H.264, MP3 and others), film looks and logo stings: "MOV to H.264 MP4" now suggests FormEncoder first (it was third) and "animated logo sting" suggests FormVFX first.
- The family list offers FormExt and FormTools, shows FormCel and FormTxt with an MCP server, and names FormSlide FormDeck. FormPromo, FormSculpt, FormSurface and FormRanker are no longer offered: nobody can install them, and `suggest_app` recommended them anyway. The bundled list now holds public apps only. When FormMCP is online, an app that opens later still appears through the signed catalogue; offline it appears with the next FormMCP release.
- The family list is generated from the family spec (built from formcompiler's registry): `setup/family.py --family PATH`, and `--check` exits 1 and names the file when the list is out of step. The generator keeps the spec it generated from as `setup/family.spec.json`, only when that spec changes the list, and CI checks the list against it. The list no longer records a registry commit or version, so the window's footer reads "List from nodemode-dev/formcompiler" and every answer says "bundled list from nodemode-dev/formcompiler".
- The README, the wiki and the agent skill name all 11 tools (they said 8) and say that an app behind `call_app` may itself refuse a change or wait for the person's answer, and what the person does then. The README's test count is 47, and SECURITY.md names 0.11.x as the supported line.

## v0.10.4 · 2026-11-11

- Connecting Codex no longer breaks a config.toml that holds a multi-line string (`"""` or `'''`) with a line such as `[mcp_servers.formmcp]` inside it. That text used to read as FormMCP's own section, so Codex showed as connected, and Connect rewrote the lines inside the string, closing quotes included, after which Codex could not load the file. Text inside a multi-line string is now never read as a section.
- A Codex config.toml that is not valid TOML is refused with the reason (for example "line 1: unclosed table, expected `]`") and left unchanged; the status shows the same reason. Before, Connect added FormMCP's section to the broken file and reported connected. Every Codex change is now also checked before it is saved: the result must be valid TOML, hold FormMCP's entry as written (or none after Remove) and leave every other setting the same, or nothing is written.
- Connect and Remove in Cursor change only FormMCP's entry in mcp.json. Before, the whole file was rewritten: keys sorted, two-space indents, `1.50` saved as `1.5` and escapes such as `é` turned into characters. Now every other byte stays as it was (indents, key order, numbers, escapes, Windows line endings and a byte order mark), the new entry is indented like its neighbours, and removing it gives back the file as it was before Connect.
- The status of a Cursor mcp.json that is not plain JSON now says why it cannot be connected: FormMCP edits only plain JSON and leaves a file with comments or trailing commas alone. Connect still refuses such a file and changes nothing.
- Removing FormMCP from a Cursor mcp.json that had no `mcpServers` before Connect gives back that file byte for byte. Before, Remove left an empty `"mcpServers": {}` behind. An `mcpServers` object the person wrote themselves is kept, empty, when FormMCP's entry was its only one, unless its bytes are exactly what Connect would have added.

## v0.10.3 · 2026-11-10

- Connecting Codex no longer breaks its config.toml. A `formmcp` entry written another valid way (a comment after the header, spaces or quotes in it, a byte order mark, or `formmcp = { ... }` under `[mcp_servers]`) used to read as not connected, and Connect added a second `[mcp_servers.formmcp]` table that Codex could not load. FormMCP now finds its section in any of those forms, and one it cannot edit shows as taken and is left alone.
- Another agent's server named `formmcp` is now really left alone. An entry counts as FormMCP's only when its command is FormMCP (the `formmcp` launcher, `formmcp-cli`, or the installed app); before, a foreign entry whose text mentioned formmcp anywhere (an env subtable, a package name such as `formmcp-server`, or Claude Code's own "claude mcp remove formmcp" hint) still read as connected and was replaced.
- On Windows, Claude Code installed with npm is found and can be connected. FormMCP picked the extensionless shim in the npm folder, which Windows cannot run, instead of `claude.cmd`.
- A Codex or Cursor config that cannot be read (for example a Cursor file saved in a Windows code page, or one without read permission) is no longer replaced by a file holding only FormMCP. Connect refuses it with the reason, and the client's status shows the reason too.
- Before and after hook commands keep Windows paths: `C:\Tools\check.exe` used to lose its backslashes, so a before hook refused every call. A backslash now escapes only a quote or another backslash.
- A Cursor mcp.json saved with a byte order mark is read: it used to show as not connected and Connect refused it. The refusal for an mcp.json that is not valid JSON now also says that comments are not supported.
- Reconnecting or removing Codex keeps comments and blank lines that sit above the next server's section.
- Codex and Cursor configs are written to a temporary file and renamed into place, so an interrupted write cannot leave them empty; a symlinked config stays a link. Backups made in the same second no longer overwrite each other, and Connect on a client that is already connected with the same entry writes nothing and makes no backup.
- `./formmcp mcp --client codex` passes `--client` on, as the wiki describes, and `formmcp.bat cli` and `formmcp.bat family` pass more than nine arguments.
- An imported profile that names an app by its display name or in another casing (`FormVis`) now takes effect: it is stored under the app's id.

## v0.10.2 · 2026-11-10

- Another agent's server named `formmcp` is left alone. Connecting Codex or Claude Code used to read any entry called `formmcp` as FormMCP's own and overwrite it; the check now ignores the line that names the server and looks at the rest of the entry (for Claude Code everything `claude mcp get` prints after its first line, for Codex the section body), and it matches `formmcp` in any case so an installed app's own path (`FormMCP.app`) still counts as FormMCP's. A foreign entry shows as taken.
- `formmcp.bat cli ...` and `formmcp.bat family ...` on Windows pass the right arguments (the command word was passed along before) and return the program's real exit code, as `formmcp.bat mcp` now does too.

## v0.10.1 · 2026-11-09

- Each app card keeps its content inside its edge. With an app installed, the Tools button and the state pill (Live, Public, Coming) no longer spill past the card; a long installed line now ends in an ellipsis and the badge line wraps on a narrow card.

## v0.10.0 · 2026-11-09

- The three demos open inside the app. A Demos button at the top right of the window shows a panel with one card per demo (its screenshot, title and what it shows); on macOS the Help menu has an item for each. A demo opens in a window of its own, the same page as the browser demo, in its prepared state: the window and the Lab, connecting agents, or safety and activity. It is a sandboxed copy that has no access to FormMCP's commands, so it never changes your settings, your agents' files, the keychain or any app; close the window to leave it.
- The demo pages ship in the app's bundle from their committed builds, so nothing new is added and every file stays credited in the demo's `CREDITS.md`.
- Agents can open a demo with the new MCP tool `demo_open` (`window`, `connect` or `safety`) while FormMCP's window is open.
- The app's commands are now declared, and only the splash and main windows may call them.
- The browser demos are rebuilt for the version they show.

## v0.9.1 · 2026-11-07

- Merges Greg's pull request, docs(readme): updates come through FormPortal. FormMCP has no in-app updater, so the README's Download section now says FormPortal keeps it up to date, with a link, and that a new version can also be downloaded from the links above.
- Releases it with the extension host from v0.9.0 below. The app and the demos are otherwise unchanged; the demos are rebuilt for the version they show.

## v0.9.0 · 2026-11-07

- Extensions, made to the Form Extension Contract (API 1). FormMCP reads FormPortal's `enabled.json` and form.ext's `dev.json` for `formmcp`, checks each manifest with the contract's rules and messages, and serves an extension's own files to a sandboxed frame (`formext://` in the app). The Extensions button in the filter row lists each extension's commands, opens the Extensions panel (name, version, source, permissions, state or the reason it was refused) and reloads the list; Manage in FormPortal opens FormPortal's extensions for FormMCP.
- An extension asks once per version, before its frame exists, for what it needs. It reads the apps, agents, profiles and HTTP state, and changes FormMCP's settings only through the window's own commands, as one step that Undo puts back; the safety settings, secrets, hooks, tracing and the token stay out of its reach. Files it saves go to Downloads after FormMCP asks for the name.
- Agents reach extensions with the MCP tools `extensions_list` and `extension_command`, and with `formmcp cli extensions` and `formmcp cli extension ID COMMAND`; commands run in the open window.
- The install list and the file check now find FormPortal's folder by FormPortal's own rule (on macOS `studio.formai.portal`, or `dev.formai.portal` when only that exists).
- The API for extension authors is `docs/EXTENSIONS.md`. No extension ships with FormMCP.

## v0.8.4 · 2026-11-07

- Two more browser demos beside the first, each running the real FormMCP window and linked from a small row at the top of all three. `demos/connect/` shows how agents are connected: the exact config FormMCP writes for Claude Code, Codex and Cursor from the file as it is on disk, HTTP mode with its token and each refusal, and what each agent sees under a profile. `demos/safety/` shows what FormMCP hides, checks and records: a recorded session replayed against the Safety settings, before-call and after-call hooks, tracing with the OTLP bodies, and the file check on installed apps. Credits are in each demo's `CREDITS.md`. The app itself is unchanged.

## v0.8.3 · 2026-11-07

- Fixes the 0.8.2 desktop build: the transparent splash needs Tauri's macOS private API, and the crate feature that goes with it was missing. Nothing else in the app changed.

## v0.8.2 · 2026-11-07

- FormMCP opens with the Form family's splash: a rounded dark card with the app icon and a progress bar that stays for at least 2.6 seconds, then the window appears whole with no white frame. On macOS the card's corners are cut round to match. Nothing else in the app changed.

## v0.8.1 · 2026-11-07

- The browser demo opens on the family's real pictures: each app card carries its app's own icon, a reel of nine Form apps' verified demo screenshots sits above the clients, and the Lab has a Flows tab that replays three realistic tasks (a trailer, a podcast episode, a poster) as the MCP calls an agent would make. Credits for every picture, and for the photographs, footage and recordings visible in the screenshots, are in `demo/CREDITS.md`. The app itself is unchanged.

## v0.8.0 · 2026-11-07

- An offline browser demo in `demo/`: open `demo/index.html` (no install, no server) to use the real FormMCP window on the real family list, with a Lab that ranks apps for a task with `suggest_app`, runs the MCP tools in a console and hides secrets in results. Nothing is installed or sent anywhere. The app itself is unchanged.

## v0.7.8 · 2026-11-04

- README in the Form family template (Mackin's #6), merged with main. Nothing in the app changed.

## v0.7.7 · 2026-11-04

- The README is rewritten in the Form family layout, with screenshots of the window. Nothing in the app changed.

## v0.7.6 · 2026-11-03

- The app is named FormMCP in its window, title bar and installers, and it has the unified Form family icon. The command line, the bundle identifier and the program names are unchanged.
- The installers and the app metadata name NodeAgentc, Inc. as the publisher, with the licence (GPL-3.0-only): the bundle sets `publisher`, `copyright`, `license` and `licenseFile`, so the macOS About panel, the Windows file properties and installer, and the Linux packages say the same. No change to the app itself.

## v0.7.5 · 2026-11-02

- The family catalogue is read from the public download store, `https://dl.formai.studio/catalog/apps.json` with its signature beside it, instead of formcompiler's private release page. `FORMMCP_CATALOG` still overrides it.
- This build trusts the family's production catalogue key (`P3Cgp37EmB2jOBtTWRNFtO8xMq8hsb+Ii3U5+UrYNtY=`), so a catalogue formcompiler signs is used instead of being refused as untrusted.
- Links to the Form repositories point at the `nodemode-dev` organisation, and the built-in family list is regenerated from formcompiler 0.6.1: it now holds 24 apps, FormPromo and FormRanker among them.

## v0.7.4 · 2026-10-26

- A test suite checks the family list and the signed catalogue, which apps this computer can reach, the MCP server over stdio and over HTTP (its access token, Host and Origin checks), and that a call to an app that cannot start fails at once with the reason; it runs on every change. Nothing in the app changes.

## v0.7.3 · 2026-10-26

- Release builds keep their symbols (`strip = false`), because macOS builds fail when the release profile strips the binary. Nothing in the app changes.

## v0.7.2 · 2026-10-25

- The window's build tooling moves to Vite 8.3.5, which clears two command-injection advisories in the development server's editor launcher. It is a development dependency only; nothing in the installed app changes.

## v0.7.1 · 2026-10-25

- The file check uses FormPortal's own record: FormPortal 0.46.0 records every installed file's SHA-256, and formMCP compares the install with it before starting the app, so a change made before formMCP first started it is caught too. With an older FormPortal, formMCP compares with what it recorded at the first start, as in 0.7.0.

## v0.7.0 · 2026-10-25

- Secrets in the system keychain: keep a secret for an app (form.md's `FORMMD_MCP_TOKEN`, say) and formMCP gives it to that app's server as an environment variable when it starts it. Only the name is written to settings.json.
- Secrets hidden: known secrets and token-shaped text (API keys, access tokens, JWTs, private keys, password and token assignments) are replaced in what apps send back before an agent sees it (on by default), and always in the activity log.
- A file check before an installed app starts: formMCP records an installed version's files the first time it starts it and refuses to start it if they change, with the files named. Record again accepts a change you made.
- Hooks: a command of yours runs before each app tool call and can refuse it (a failure or timeout refuses too), and another after each call with the outcome.
- Tracing: each call and app start can be sent to an OpenTelemetry collector over HTTP as a trace and metrics, with names and outcomes only.
- The window's Safety panel holds all of this; the command line gains `secret`, `verify`, `redact`, `hook` and `telemetry`.
- On Linux, building formMCP now needs libdbus (`libdbus-1-dev` and `pkg-config` on Debian or Ubuntu); a desktop with WebKitGTK already has it.

## v0.6.0 · 2026-10-25

- Profiles: save what an agent gets (apps off, tools off, start policies) under a name, choose a profile per agent, and export or import it as one file to share. A profile only ever turns more off, never less.
- Start policies per app: start on demand and stop after 10 idle minutes (the default), start in the background when an agent's session starts, or keep running while formMCP runs.
- When a profile turns an app off, the agent is told which profile did it.
- The activity log shows apps stopped for being idle and how each app was started.
- `formmcp start` and `formmcp profile` on the command line.

## v0.5.0 · 2026-10-25

- formMCP also answers over HTTP, on this computer only: Start in the window (or `formmcp serve`) and point an agent at `http://127.0.0.1:5625/mcp` with the access token. Copy setup gives the address, the header and a ready Claude Code command; New token replaces the token at once.
- Choose which apps each agent gets: pick Claude Code, Codex, Cursor or other agents, and switch apps on or off for it.
- Turn single tools off, for every agent, from an app's Tools panel.
- Apps' own resources and prompts come through four new tools: `app_resources`, `read_app_resource`, `app_prompts` and `get_app_prompt`.
- Changes in the window apply to running agents from their next request.
- The activity log shows HTTP starts, stops and refused requests, and which agent each session counts as.

## v0.4.2 · 2026-10-24

- formMCP is a registered Form app: formcompiler builds and releases it, and FormPortal, FormTray and FormRanker know it as `formmcp`, formMCP, `ai.nodemode.formmcp`.
- `./build_app` (macOS and Linux) and `build_app.bat` (Windows) build the desktop app and its installers.
- The family list includes formskills, and no longer could include formMCP itself.

## v0.4.1 · 2026-10-24

- Skills are no longer part of formMCP: the window's Skills filter and badge, and the `skills` field in `family_apps` and `./formmcp cli apps`, are gone. The Form apps' released skills are in formskills, and formMCP tells agents so.

## v0.4.0 · 2026-10-24

- The window connects formMCP to Claude Code, Codex and Cursor with one button each, and shows whether each is connected.
- Each app's card shows whether it is installed, its version and how formMCP reaches it, and, for apps with an MCP server, an "Always show tools" switch.
- An Activity panel shows sessions, tool calls and app starts as they happen, from a log every formMCP server writes; arguments and results are never recorded.
- Claude Code counts as connected only when formMCP is in your user settings; a project's `.mcp.json` no longer reads as connected.

## v0.3.0 · 2026-10-24

- `suggest_app`: the task in the person's words in, the Form apps that fit out, best first, each with the next step (load its tools, install it with FormPortal, install FormPortal first, or why an agent cannot drive it yet).
- The family list comes from the signed family catalogue, checked against the same keys FormPortal trusts, with FormPortal's kept copy when offline and the built-in list as the fallback; every answer says which list was used and why.
- One app's own tools can be shown directly in formMCP's tool list (`./formmcp cli expose <id> on`).
- `./formmcp cli agents install` adds formMCP to Claude Code, Codex and Cursor for your user account (`status`, `remove`), backing up each file and leaving other servers alone.

## v0.2.0 · 2026-10-24

- formMCP reaches each Form app's own MCP server: `app_tools` starts it and lists its tools, `call_app` runs one and returns the app's result unchanged. Only the app the task needs is loaded.
- An app is started through its checkout's own launcher (folders in `FORMMCP_DEV_ROOTS`; `./formmcp` uses the folder beside its checkout) or through FormPortal (`app-mcp`) for an installed app. `family_apps` shows whether each app is installed and how it can be reached; `./formmcp cli reach` shows the same.
- An app's failure to start comes back with its own last output, for example form.md asking for its token.

## v0.1.0 · 2026-10-24

- First version: the Form family list generated from formcompiler's registry, the MCP server with `family_apps` over stdio (from a checkout or from the installed app with no window), the command line (`apps`, `app`, `mcp`, `version`), and a window listing the family with filters for MCP server and skills.
- Wired for Claude Code (`.mcp.json`), Codex (`.codex/config.toml`) and Cursor (`.cursor/mcp.json`), with the `formmcp-harness` skill.
