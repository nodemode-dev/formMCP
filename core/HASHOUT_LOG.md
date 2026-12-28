# HASHOUT_LOG · core · formMCP

Living log for `formmcp-core`, `formmcp-cli` and `setup/family.py`. Source files stay comment-free; what they would have said lives here.

Current build version: v0.18.2
Last updated: 2026-12-25 · v0.18.2 the newest key wins and is read when its app starts, one server for each app, calls that can be stopped, progress, and smaller fixes (#v0-18-2)
Last updated: 2026-12-23 · v0.18.1 no core change (the browser's right-click menu: ../frontend/HASHOUT_LOG.md #v0-18-1)
Last updated: 2026-12-21 · v0.18.0 doctor, FormPortal's reason, `run mcp` and `--check`, the encrypted fallback for secrets (#v0-18-0)
Last updated: 2026-12-16 · v0.17.1 no core change (the Android shell's serving output and Vite 8.3.8: ../android/HASHOUT_LOG.md section 3, ../frontend/HASHOUT_LOG.md #vite-838)
Last updated: 2026-12-14 · v0.17.0 FormPortal's apps folder honoured (formVFX #57), every public app and formMCP itself in the list with their suite fields, providers, the agent dock, window commands shared with Android, bundled FormSlot; 2026-12-11 · v0.16.1 no engine changes; v0.16.0 the finder knows Grok and every install line, claude started on Windows without unchecked cmd.exe words, Grok is the fifth agent; 2026-11-30 · v0.15.1 no engine changes beyond the version; v0.15.0 full third-party licence texts, a gone agent program and the disk image refusal (logged with their changes); 2026-11-20 · v0.14.1 no engine changes; v0.14.0 no engine changes; v0.13.0 Antigravity has its own switches and profiles; 2026-11-19 · v0.12.0 Antigravity is the fourth client, Claude Code is found on PATH, in the known install folders or on the shell's PATH, the tests reach only a stand-in for it; 2026-11-19 · v0.11.0 own answers sent once as text, a failed app start answered at once for 60 seconds, 120 seconds to start, one slow call no longer holds up every HTTP session, the catalogue can mark an app unreleased, hooks cover resource reads and prompts, suggest_app stems and weighs words, the family list generated from the family spec and the spec kept beside it, the list carries no registry version; 2026-11-11 · v0.10.4 Codex sections never found inside multi-line strings, an invalid config.toml refused, every Codex edit checked before it is saved, Cursor edits change only the formmcp entry's bytes, the plain-JSON reason in the Cursor status; 2026-11-10 · v0.10.3 imported profiles keyed by app id, launchers pass every argument, host files written whole with unique backups, comments after the Codex section kept, Cursor files with a byte order mark, hook commands keep Windows backslashes, an unreadable host file is refused, programs found by Windows extensions, ownership from the entry's command, Codex entries in any TOML form; 2026-11-10 · v0.10.2 the agent check no longer matches its own header, formmcp.bat branches run at run time; 2026-11-09 · v0.10.0 demo_open; 2026-11-02 · the catalogue from the public download store; 2026-10-26 · the test suite (cli/tests, core/tests); 2026-10-25 · the file check against FormPortal's record; keychain secrets, redaction, the file check, hooks and tracing; profiles and start policies; HTTP, apps per agent, tool switches, resources and prompts; formMCP in the registry, never in its own list; skills out of formMCP; the activity log and Claude Code's user scope; the signed catalogue, suggest_app, always-expose, agents install; the gateway; the family list and the MCP server

## v0.18.2 · keys, app servers shared by several agents, and calls that can be stopped {#v0-18-2}

### keybox.rs, secrets.rs, mcp.rs · the newest key wins, and a key is read when its app starts
- refers-to: core/src/keybox.rs :: turn, get, set, keep, delete, all · core/src/mcp.rs :: Gateway::new, Gateway::reload_settings · core/src/secrets.rs :: set, remove, env_for, remember_all
- kind: fix
- logged: v0.18.2 · 2026-12-25

`set` drops the file copy whenever the keychain takes a value, so a value in `secrets-private.json` is always newer than the keychain's: `get` uses it first and moves it back. The keychain is still asked before the move, so a computer without one does not write the file at every read. There is one formMCP for each agent, so every change, a move back included, holds `keys.lock` over all of them; `get` looks at the file before the keychain and once more in turn, because the other order can miss a value that is moved in between. The lock is held through a keychain question on purpose: another program that needs the same key would only ask the same question. A file that exists but cannot be read is an error for a save, never an empty list to write over.

A key that is removed while the keychain refuses leaves an empty sealed value in the file, because an older one may still be in the keychain; the next `get` that reaches the keychain takes that one out and drops the empty value. `secrets.rs` reads the settings again after the keychain has answered, in turn: a keychain question can stay open for minutes, and saving the settings read before it put back whatever was changed in between, the names of other keys included.

The gateway no longer reads every kept secret when it starts, which raised keychain questions while an agent was connecting. This replaces the last sentence of the encrypted file entry in v0.18.0 below. `env_for` remembers a value for `redact.rs` when it hands it to an app, so an exact value is hidden from the first start of its app in that process; the token shapes are always hidden. `redact check` still reads them all.

### settings.rs · the access token is replaced only when it holds nothing
- refers-to: core/src/settings.rs :: token, first_token, rotate_token
- kind: fix
- logged: v0.18.2 · 2026-12-25

A token that cannot be read is an error, because a new one locks out every agent that was set up with the old one. The first token is made with `create_new`, so of two programs starting together the second reads the first one's; the short retries are for a file that is still being written. A link whose target is missing is "not found" to a reader and "exists" to `create_new`, so that case is told apart after the retries.

### mcp.rs, child.rs · one server for each app, whoever asks first, and an orderly end
- refers-to: core/src/mcp.rs :: Pool (starting, users), Pool::collect, Pool::drop, Gateway::server, Gateway::start_aside, Gateway::start_early, Gateway::sweep_idle, Gateway::idle · core/src/child.rs :: STOP_GRACE, Drop for AppServer
- kind: fix
- logged: v0.18.2 · 2026-12-25

Each app has a gate. The order is always the gate and then the pool lock; code that holds the pool lock may only try a gate, never wait for it. The gate is held while the app starts and while it is being stopped, so there is never a second server beside the first, and the pool lock is never held during either, so other apps and sessions go on. `start_early` looks and enters itself in `pending` under one pool lock for the same reason. `users` holds the agents that have used the running app or start it with their session; it is stopped as idle only when all of them leave it on demand. A server is told to end by closing its input. It then has 1.5 seconds, not two, because agents wait about two seconds for formMCP itself before they stop it, and for the same reason all open apps are closed side by side when a session ends.

### watch.rs, mcp.rs, child.rs, http.rs, extensions.rs · calls that can be stopped, and progress
- refers-to: core/src/watch.rs :: Watch, Calls (arrived, left, answered) · core/src/mcp.rs :: serve, unread, read_line, answer_watched, progress_to · core/src/child.rs :: AppServer::request, STOP_CHECK · core/src/http.rs :: handle · core/src/extensions.rs :: ask_window · core/Cargo.toml :: libc
- kind: feature
- logged: v0.18.2 · 2026-12-25

stdin has its own thread, which only notes requests and cancellations; everything is still answered by one thread, in order, so nothing is written twice or out of turn. `Calls` is keyed by session and request id, the id as JSON, so 1 and "1" differ and an HTTP session cannot stop another's call. A stopped call gets no answer (the MCP rule), and one still in the queue is dropped without being sent. An app that is starting is left to finish, since the start may be shared. Progress is passed on with the agent's own token, and only for the running request, so a late notice of a stopped call is not told as progress of the next one; there is none over HTTP, which has no server stream.

An agent that is gone counts as having stopped its calls. Over HTTP that is DELETE, not a closed connection, which MCP says is not a cancellation. Over stdio a closed stdin is not enough, because scripts write their requests, close the pipe and read on, so `unread` asks the system whether anyone still holds the other end of stdout. libc was already a dependency on macOS and is in the lock file through others. Windows has no such question for a pipe, so there a call runs to its end as before.

### mcp.rs, child.rs · long lists, and how many apps suggest_app gives
- refers-to: core/src/child.rs :: PAGES_MAX, list_all · core/src/mcp.rs :: marked, suggest_app
- kind: fix
- logged: v0.18.2 · 2026-12-25

The protection against an app that sends the same page for ever is the set of cursors already seen; the page limit is only the last stop, so it went from 50 to 1000. A list cut by either is marked `truncated` instead of passing for whole. In `suggest_app` a limit of 0 means none was given, which is what models mean by it, and apps that are off are left out before the best are picked.

### hooks.rs, clients.rs, http.rs, log.rs, doctor.rs, reach.rs, redact.rs · smaller ones
- refers-to: core/src/hooks.rs :: startable, program_file, quoted_path · core/src/clients.rs :: claude_state, claude_line, Link::Unknown, prune_backups · core/src/http.rs :: Reply::too_large, read_out · core/src/log.rs :: record · core/src/doctor.rs :: run · core/src/reach.rs :: Places::checkout · core/src/redact.rs :: value, base64ish
- kind: fix
- logged: v0.18.2 · 2026-12-25

A hook with a relative path is refused when it is set, because agents start formMCP from any folder; one that was saved before keeps running as it did. `claude mcp get` has no machine-readable form (seen with 2.1.358), so its lines are matched without regard to capitals, colour or bullets, and an answer that still cannot be read is `Unknown`, which Connect leaves alone, because writing over an entry nobody could read is worse than a card that says so. Backups are pruned by the exact shape of the name `backup` gives them, so a copy a person made stays. After a 413 the rest of the request is read and thrown away: closing with input unread resets the connection, and the answer is lost. The log's size is read again under `log.lock` before the rename. Doctor starts an app through its checkout when that is the route agents get, without the file check, which is for installs. Folder names in a dev root are matched without regard to case; the names in the family list stay as they are. Under `data` and `blob` only long base64 text is passed over; short values are looked at even when they could be base64, because most keys look like that too.

### family.rs, settings.rs, family.json · FormDeck under formdeck, and the settings made under formslide
- refers-to: core/src/family.rs :: RENAMED, current_id, Family::get · core/src/settings.rs :: Settings::read, with_current_ids, rename_in, rename_keys · core/data/family.json · setup/family.spec.json
- kind: fix
- logged: v0.18.2 · 2026-12-28

formcompiler's catalogue calls FormDeck `formdeck` since 0.35.3; the bundled list still said `formslide`. `catalog.rs` merges by id, so the signed catalogue added a second FormDeck beside the bundled one. The id is changed in the kept spec and the list is generated from it, as in formSkills 0.17.2.

Settings are kept by id, so without more a FormDeck that was off for an agent would be offered to it again. The old id is read as the new one in `Settings::read`, which every reader and `save` go through; the file itself changes with the next save. Where both ids have an entry, what is off stays off, tools off are joined, and the new id's start policy wins. `Family::get` takes the old id too, so commands and shared profile files that name it still work. A secret is not carried over: its value is in the keychain under the old account, and a name without its value would stop the app from starting.

The three demos have their own built copy and their pictures are named after the old id; both change when the demos are next built.

### agents.py · the manifest says that formMCP loads extensions
- refers-to: setup/agents.py :: extensions · core/src/extensions.rs :: API · agents/manifest.json
- kind: fix
- logged: v0.18.2 · 2026-12-28

`extensions` was a fixed null, which the family spec reads as "loads none", so form.ext's host list, made from that spec, left formMCP out. The version is now read from `API`, the same constant that decides which extensions are accepted.

## v0.18.0 · doctor, FormPortal's reason, one MCP command and the encrypted fallback {#v0-18-0}

### doctor.rs, child.rs, mcp.rs · which apps cannot be started, and why
- refers-to: core/src/doctor.rs :: run, Report, Row, LIMIT · core/src/child.rs :: portal_reason, start_within · core/src/mcp.rs :: start_app_server · cli/src/main.rs :: doctor
- kind: feature
- logged: v0.18.0 · 2026-12-21

`formmcp-cli doctor` starts every installed app's server through the same route an agent's call takes, asks for its tools with a 20 second limit, and lists apart the apps that say they have a server while their release names no program. That sentence and every other reason come from FormPortal: `portal_reason` takes it from what `formportal app-mcp` wrote to its error output, so formMCP does not judge a second time what FormPortal already decided. An app that ends before it answers is given a moment for its error output to arrive, since the pipe that closes first is not always the one with the reason.

### mcp.rs, setup/agents.py · run mcp, mcp, --mcp and --check
- refers-to: core/src/mcp.rs :: run_from · cli/src/main.rs :: main · src-tauri/src/lib.rs :: run · formmcp · formmcp.bat · setup/agents.py · agents/manifest.json
- kind: feature
- logged: v0.18.0 · 2026-12-21

The Form family starts every MCP server with `run mcp`. The window's program, the command line and the launcher all go through `run_from`; `mcp` and `--mcp` do the same. `--check` prints one JSON line and stops. agents/manifest.json is new and is written by `./formmcp agents sync` from the running server's own `tools/list`.

### keybox.rs, secrets.rs, providers.rs · an encrypted file where there is no keychain
- refers-to: core/src/keybox.rs :: set, get, known, delete, Kept · core/src/secrets.rs :: set · core/src/providers.rs :: has_key · core/Cargo.toml :: aes-gcm (Apache-2.0 or MIT)
- kind: change
- logged: v0.18.0 · 2026-12-21

On a Linux desktop without a Secret Service a secret or a provider key could not be kept at all. It now goes into `secrets-private.json` in formMCP's folder, sealed with AES-256-GCM, its key in `.store-key` beside it, both mode 0600: FormVis's scheme, which the owner asked for in every app that keeps keys. The value moves to the keychain the next time it is read while one is there. CLAUDE.md still says that a secret is only ever in the keychain; that line is older than this and is left for the owner to reword. Plain text in a file is still never written. `keys.json` holds names and whether each is set, so showing the list no longer opens the keychain and its prompt. Starting the gateway still reads the saved secrets, because the log's scrubber has to know them.

## v0.17.0 · the Android suite release {#v0-17-0}

### formportal_paths.rs, verify.rs, cli main.rs · FormPortal's apps folder is honoured (formVFX #57)
- refers-to: core/src/formportal_paths.rs :: portal_root, apps_folder, apps_folder_in, install_path, install_path_in, recorded_path_in, product_folder_in · core/src/verify.rs :: inside, check · core/src/extensions.rs :: portal_root · core/src/reach.rs :: portal_root · cli/src/main.rs :: reach
- kind: change
- logged: v0.17.0 · 2026-12-14

`verify::check` compared an install against `<root>/apps/<app>` only, so an app FormPortal had put in a chosen apps folder (Preferences, Apps) was refused as "outside FormPortal's own apps folder" and never started. The folder now comes from `formportal_paths`, the sprint's contract C1, which follows `formportal/core/src/portal.rs` (`apps_dir`, `app_dir`, `app_base`): read `<root>/preferences.json` (missing or unreadable means defaults), then `app_folders[product]` when set and not blank, else `apps_folder` when set and not blank, else `<root>/apps`. The check compares the recorded `current.path` against that folder plus `/<product>`, and the refusal names the folder it resolved. Only the two fields are read, so a preferences file whose other fields formMCP does not know is still used; FormPortal reads the whole file and falls back to defaults when any field is malformed, which formMCP does not copy. Every other check is unchanged: FormPortal's file record, formMCP's own record, the trust step. `portal_root` moved into the module unchanged and `extensions::portal_root` and `reach::portal_root` call it, so the extensions folder, the kept catalogue and `installed.json` come from the same root. `reach` now prints each app's resolved folder and recorded install, so a person can see which folder formMCP checks. `install_path` gives the recorded path, else where FormPortal would put that channel.

### family.py, family.rs, catalog.rs, reach.rs, mcp.rs, suggest.rs · every public app, formMCP included, with its suite fields
- refers-to: setup/family.py :: SUITE_FIELDS, has_mcp, suite, build · core/src/family.rs :: App::suite, Suite, Suite::on_android, SELF_ID · core/src/catalog.rs :: merge · core/src/reach.rs :: Places::reach · core/src/mcp.rs :: start_app_server, family_apps · core/src/suggest.rs :: next_step · setup/family.spec.json
- kind: change
- logged: v0.17.0 · 2026-12-14

The sprint's work list puts formMCP in its own list, so the generator no longer skips `formMCP` and the catalogue merge no longer skips `formmcp`. formMCP never starts itself as a child: `reach` gives its own row no route, `start_app_server` refuses it with "this server", and `suggest_app`'s next step says its tools are already in the connection. The list carries the per-app fields of contract C6 (`android`, `mcp`, `skills`, `providers`, `assistant`, `agents`, `menus`, `formslot`) under one key, `suite`, because the list's own `mcp` is already the bool that every reader and test uses; only objects are copied, and `agents` only when it carries `desktop` or `android`, as formadaptor 0.5.0 writes it beside the older `mcp` and `skills`. `mcp` is read from `agents.mcp` when that is a bool, else from `mcp.available`. In Rust every field is an optional JSON value with `#[serde(default)]`, so an older family file, or a field that changes shape, still loads. `family_apps` adds `android` only when the list says, the window's snapshot passes `suite` whole, and `formmcp-cli app <id>` prints it.

FormAnything, FormAvatar, FormBlocks, FormChem, FormDepth, FormLingo, FormMark, FormShot and FormSocial were added to the kept spec in formadaptor's own entry shape from formcompiler's `apps/<app>.json` and formadaptor's `spec/ids.json` (id, app, repository, site, catalogue name, kind, summary, licence, state, launcher, `agents.mcp` and `agents.skills`). Their `release` is null: GitHub's release pages could not be read from this session, so the list says not released until formadaptor's next run fills them. The spec's `content_sha256` was recomputed with formadaptor's own rule (sorted keys, compact JSON, without `generated` and the hash), checked first against the unchanged file. formbench stays out, as a private entry. 47 apps.

### providers.rs, settings.rs · the provider setting (contract C2)
- refers-to: core/src/providers.rs :: PRESETS, Providers, Provider, Assistant, settle, upsert, remove, key_set, key_remove, key_of, rows, models, wire_for, send · core/src/settings.rs :: Settings::providers, Settings::assistant, Settings::desktop_titlebar
- kind: change
- logged: v0.17.0 · 2026-12-14

`settings.json` holds `providers` (`active` and `list`) and `assistant.enabled`, the shape of C2; both are left out of the file while they are the defaults, so an untouched settings file does not change. `settle` keeps all nine presets in the table's order with their names, addresses and `key_ref`, lets only Ollama's address be changed, and falls back to OpenCode (id `opencode-zen`) when the active id is gone. A custom provider needs a name and an https address (or http on this device); Ollama's address may be any http address, for a computer on the network. Keys live in the system keychain under formMCP's service with the account `provider:<id>`, never in `settings.json`; `rows` says only whether one is kept. On Android the keychain crate has no store, so the app keeps keys itself and hands one to the engine for one call through `FORMMCP_PROVIDER` and `FORMMCP_PROVIDER_KEY`. `models` reads `GET /models`; an entry counts as Anthropic-compatible when any of its fields other than `id` says "anthropic". `wire_for` follows C2: Anthropic uses Messages; OpenCode sends `gpt-` models to `/responses` and Anthropic-compatible ones to `/messages`; everything else uses `/chat/completions`. Round 2 (orchestrator, OpenCode's current docs): the OpenCode preset is named OpenCode and its address is `https://opencode.ai/inference/openai/v1`; `endpoint` sends its model list to `https://opencode.ai/inference/v1/models` and its Messages calls to `https://opencode.ai/inference/anthropic/v1/messages`. `settle` rewrites a stored `/zen/v1` address to the new one, which is harmless as the old one still answers. OpenCode Go stays at `https://opencode.ai/zen/go/v1`. `send` turns one message list (chat-completions shape, with `tool_calls` and `tool` replies) into each wire's body and each answer back into that shape. A failed call names the provider and its status and the provider's own message, never the key or the body.

### dock.rs · the agent dock (contract C3)
- refers-to: core/src/dock.rs :: ENTRIES, rows, start, in_terminal, install_hint, ollama_answers
- kind: change
- logged: v0.17.0 · 2026-12-14

The eight entries, ids and labels are C3's. Each program is looked for with `programs::find` (PATH, the known folders, then the shell's PATH), so a window opened from a desktop launcher finds the same programs a terminal does. Cursor counts as found with `cursor-agent` or `cursor`; Ollama with `ollama` or a server answering `GET /models` at the Ollama provider's address within 2 s; the providers entry always. Missing entries carry their install line: `programs::install_line` where the shared finder has one, else the entry's own (OpenCode's installer, Ollama's download page). Starting a command line agent opens a new terminal in the home folder running it: Terminal through `osascript` on macOS, a new console window on Windows (through `programs::start`, so npm shims get the same checks as `claude`), and on Linux `$TERMINAL` or the first of ten common terminals. The Cursor editor and Antigravity start as programs. Ollama and the providers entry open the provider setting in the window. `start("terminal")` is the dock's Open Terminal.

### window.rs, cli main.rs · one set of window commands for the desktop and Android
- refers-to: core/src/window.rs :: call, snapshot, profiles_of, tool_rows, safety_now · cli/src/main.rs :: engine
- kind: change
- logged: v0.17.0 · 2026-12-14

The snapshot, profile rows, tool rows and the Safety state moved here from the shell unchanged, so the desktop shell and the Android app read the same code; the snapshot also carries each app's `suite`, and skips the five agent cards on Android, where none of those programs run. `call` adds the commands the new window parts need (providers, keys, models, the assistant, the dock, the titlebar choice) and the subset Android's window uses, each a read or a `Settings` change saved the same way as before. The assistant's system words say it acts only through formMCP's own menu commands; each assistant call is logged with the provider id, the outcome and how many commands it asked for, never its words. `formmcp-cli engine <command> [args]` runs one and prints JSON, which is how the Android app calls its engine.

### reach.rs · FormSlot bundled in Android builds
- refers-to: core/src/reach.rs :: Route::Bundled, FORMSLOT_ENV, Places::reach
- kind: change
- logged: v0.17.0 · 2026-12-14

Contract C8 bundles FormSlot in formMCP's APK as its own program. `FORMMCP_FORMSLOT_BIN`, set by the Android app to `libformslot.so`, gives the `formslot` row the route `bundled` (`<program> mcp` on stdio), counted as installed. Nothing else changes: on a computer without the variable FormSlot is reached as before.

## v0.16.0 · the FormAI suite release {#v0-16-0}

### programs.rs, clients.rs · the finder knows Grok and every program's install line
- refers-to: core/src/programs.rs :: HOME_DIRS, WINDOWS_HOME_DIRS, WINDOWS_VAR_DIRS, INSTALL_LINES, install_line, install_argv · core/src/clients.rs :: claude_state
- kind: change
- logged: v0.16.0 · 2026-12-11

formMCP's finder is its own Rust port of the family's shared finder (`agent_lookup.py` 1.2.0 in the Python apps), so the family's 1.2.0 changes are made here by hand. Grok Build installs into `~/.grok/bin` on macOS and Linux, `%USERPROFILE%\.grok\bin` or `%LOCALAPPDATA%\Programs\grok` on Windows; those folders join the known ones. `INSTALL_LINES` holds each program's official install line per system, the same table as the shared finder's (Cursor's Windows line is `irm 'https://cursor.com/install?win32=true' | iex`). `install_argv` gives the words that run such a line in a terminal: PowerShell on Windows, the login shell elsewhere. formMCP opens no terminal, so it uses the lines only in words: a Claude Code card that reads Not installed now says how to install it.

### programs.rs, clients.rs · a Windows start never goes through cmd.exe unchecked
- refers-to: core/src/programs.rs :: shim_words, plain_name, batch_file, shim_target, cmd_safe, short_name, start · core/src/clients.rs :: claude_with, claude_state, write, remove
- kind: change
- logged: v0.16.0 · 2026-12-11

The only agent program formMCP starts is `claude` (`mcp get`, `mcp add`, `mcp remove`); Codex, Cursor, Antigravity and Grok are set up by editing their files. On Windows `claude` is often npm's `claude.cmd`, and Rust starts a `.cmd` or `.bat` through cmd.exe. `start` follows the shared finder's `start_argv`: anything that is not a batch file (any letter case, trailing dots or spaces, a `::$DATA` name) starts directly; an npm, pnpm or bun shim is read and started as the node or bun script (or the .exe) it names, with no command interpreter at all; any other batch file is started only when `cmd_safe` passes every word (none holds `& | < > ^ ( ) ! % "` or a control character, and a spaced program path is not followed by a spaced or empty word nor holds an `@`). When that check fails only for spaces, every spaced word is given by its Windows short (8.3) name, read with `GetShortPathNameW` from kernel32 (no new dependency); the words are refused only when that is not enough, and the refusal names `FORMMCP_CLAUDE_BIN` as the way to point at `claude.exe`. The words `mcp add` gets are the same as before and in the same order; `remove` before `add` still runs first, and a refusal is now shown where a failed start was ignored. Checked on Linux, and `programs.rs` alone checked for `x86_64-pc-windows-gnu` in a scratch crate (the whole engine needs a MinGW compiler for `ring`, which this machine has not).

### clients.rs, settings.rs, cli main.rs · Grok is the fifth agent
- refers-to: core/src/clients.rs :: Client::Grok, CLIENTS, Client::label, Client::parse, grok_config, toml_config, state, write, remove · core/src/settings.rs :: CLIENT_KEYS, client_key, client_label · cli/src/main.rs :: HELP, for, profile save, agents · core/tests/host_files.rs :: antigravity_is_the_fourth_client_and_its_file_is_under_gemini_config · cli/tests/mcp_stdio_and_http.rs :: a_session_whose_name_holds_antigravity_has_its_own_switches
- kind: change
- logged: v0.16.0 · 2026-12-11

Grok Build (`grok`) keeps its user-scope MCP servers in `~/.grok/config.toml` as `[mcp_servers.<name>]` tables with `command`, `args`, `env` and the two timeouts, the same shape as Codex's file, so Grok is connected by the Codex code path pointed at that file (`toml_config`): the same section finder, the same check that nothing else changes, the same backup. That writes nothing through `grok mcp add`, so no program is started for it on any system. `CLIENT_KEYS` holds six: the five agents and other; `client_key` gives `grok` to any session name holding "grok", checked right after "antigravity". Grok also reads a project's `.mcp.json`, so this repository's serves it with no change. The two tests that list the agents now list five; the test name keeps "fourth" because renaming a test is not part of this change.

## Unreleased · full third-party licence texts {#notices}

### setup/notices.py, notices.rs, cli main.rs · THIRD-PARTY-NOTICES.txt is generated and checked
- refers-to: setup/notices.py :: npm_shipped, crate_sections, kit_section, media_sections, system_section, check_text, check · setup/notices_crates.py :: ROOT_CRATES, locked_crates, describe · core/src/notices.rs :: places, text · cli/src/main.rs :: notices, help · cli/tests/notices.rs
- kind: change
- logged: unreleased · 2026-11-29

NOTICE.md named the licences but the app shipped none of the texts, so the generator follows FormDAM's: one section per component with its SPDX licence, its source and its licence files, texts that repeat printed once at the end and referred to by number. The crates are every registry crate reachable in `Cargo.lock` from `formmcp` (the app, which also answers `formmcp mcp`) and `formmcp-cli`, for every platform, with build and dev dependencies included rather than guessed away; the files come from `cargo metadata` and, failing that, the registry folder. At the first run 516 crates, 33 of which publish no licence file (the objc2 family, webview2-com, ndk, selectors and a few more) and are listed with their SPDX licence and repository. The window has no production npm packages; Vite's module preload helper is the only build-tool code in the built script, so Vite's core MIT text is kept (its bundled-dependency list is not, as none of that reaches the window). The extension kit's Apache-2.0 text is copied unchanged from form.ext's `sdk/LICENSE` to `frontend/src/ext/LICENSE-APACHE`, so the check needs no sibling checkout. The demo media are covered by each demo's `CREDITS.md`, carried whole, with a digest as the version so an edited credits file fails the check. formMCP downloads no binaries; the Linux AppImage's WebKitGTK, GTK and GLib get a note. `--check` reads only the lock files and the repository, no network and no cargo, so CI runs it in the test job. `notices::text` looks in the resource folder, then in a debug build the repository, then beside the program: the repository comes before the program's folder because a shared build folder held another app's notices beside the test binary.

## Unreleased · a gone program and a disk image {#unreleased}

### clients.rs · an entry whose program is gone reads as missing
- refers-to: core/src/clients.rs :: Link::Missing, ClientState::program, recorded, noted, claude_state, codex_state, json_state, state, connect · core/tests/host_files.rs :: an_entry_whose_program_is_gone_shows_not_found_with_the_path, an_entry_somebody_else_wrote_names_no_program
- kind: change
- logged: unreleased · 2026-11-29

An entry counts as formMCP's by the command's name (`formmcp`, `formmcp-cli`) or as this program's path, as before. Such an entry is now `missing` when its command is an absolute path that is not a file, and `connected` otherwise; a bare name is not looked up and stays connected. `ClientState.program` carries the recorded command for `connected` and `missing` only, never for an entry somebody else wrote, and the note for `missing` names the path. Connect writes over a missing entry and remove takes it out, the same as a connected one. The host_files tests used `/x/formmcp`, a path that is not there; each scratch home now holds a stand-in file at `FormMCP/formmcp` and the tests write that path, and the two tests that start from an old entry (`/old/formmcp`) now expect `missing` before they connect.

### mounts.rs, clients.rs · no agent is connected from a disk image
- refers-to: core/src/mounts.rs :: Mount, Mount::volume, Volume, mount_of · core/src/clients.rs :: Launcher::current_for, Launcher::for_exe, Launcher::for_exe_on · cli/src/main.rs :: agents install, agents remove · src-tauri/src/lib.rs :: connect · core/tests/host_files.rs :: a_volume_is_told_apart_from_a_disk_image_by_its_mount, the_launcher_refuses_a_disk_image_and_takes_an_external_drive, an_agent_can_still_be_disconnected_while_running_from_a_disk_image, the_startup_disk_reads_as_neither_an_image_nor_a_drive
- kind: change
- logged: unreleased · 2026-11-29

`for_exe` asks `statfs` (libc, macOS only; `mount_of` is `None` elsewhere) about a program under `/Volumes` and `for_exe_on` refuses a disk image with a note to install the app first. statfs has no flag that names a disk image, so `Mount::volume` decides from what it does give: a mount point outside `/Volumes/` is the startup disk; under it, a volume mounted quarantined (macOS marks a downloaded `.dmg` that way) or read-only with any file system but `msdos`, `exfat` or `ntfs` is a disk image; everything else is an external drive. A writable image that was never quarantined (a sparse bundle made on this Mac) reads as an external drive. When statfs fails the program is taken as it is. The refusal applies to connecting only: `Launcher::current_for(on)` passes `on` through, and the window's Disconnect and `agents remove` ask with `on` false, because taking an entry out writes no program path.

## v0.13.0 · Antigravity is its own choice {#v0-13-0}

### settings.rs, mcp.rs, cli main.rs · Antigravity has its own switches and profiles
- refers-to: core/src/settings.rs :: CLIENT_KEYS, client_key, client_label · cli/src/main.rs :: help, for, profile save · cli/tests/mcp_stdio_and_http.rs :: a_session_whose_name_holds_antigravity_has_its_own_switches
- kind: change
- logged: v0.13.0 · 2026-11-20

`CLIENT_KEYS` holds five: claude, codex, cursor, antigravity, other. `client_key` gives `antigravity` to any name that holds "antigravity" in any letter case, and checks that before the other keys, so a name such as "antigravity-claude" is Antigravity and not Claude Code. Every other name that holds none of the keys is still `other`. The name Antigravity sends in `initialize` has not been seen: until it is, an Antigravity session whose name does not hold "antigravity" still counts as other agents, and `--client antigravity` or `?client=antigravity` sets it by hand. A settings.json written before this has no `antigravity` entries, which reads as everything on, the same as before for a key with no entry. Seen through `formmcp-cli for antigravity formvis off` (saved under `off.antigravity`), `for gemini ...` refused naming the five, and `formmcp-cli mcp` over stdio with the names "Antigravity" and "ANTIGRAVITY-ide" (formvis left out of `family_apps`) and "some-agent", "cursor-vscode", "claude-code" (formvis listed).

## v0.12.0 · four agent programs {#v0-12-0}

### cli/tests · the tests can reach only a stand-in for Claude Code
- refers-to: cli/tests/support/mod.rs :: Sandbox::new, Sandbox::command, Sandbox::agent_starts, stand_in, AGENT_STARTS · cli/tests/agent_programs.rs
- kind: decision
- logged: v0.12.0 · 2026-11-19

Checked first: before the finder, no Rust test could start an agent program. `core/tests/host_files.rs` calls `clients::state` and `connect` for Codex, Cursor and Antigravity only (files), and no CLI test ran `agents`; the sandbox clears the environment and gives the CLI a PATH of its own empty `bin`. With the finder a cleared environment is no longer enough: a known folder outside the scratch home (`/usr/local/bin`, Homebrew's) or the fallback login shell could give the real program to any later test that asks for Claude Code's state. So every `Sandbox` now holds a stand-in named `claude` in its `bin`, first on the PATH the finder reads first, which only writes its arguments to `agent-starts.log` in the sandbox, and every command the sandbox builds carries `FORMMCP_NO_SHELL_PATH`. The stand-in is written on Unix only (CI runs on Linux); the CLI tests were never run on Windows. `agent_programs.rs` holds what was seen working by hand: the order (override, PATH, known folders, shell asked last and only when needed), the known folders, a stand-in shell asked for its PATH with profile noise around it and a shell of an unknown name not started, the started program's PATH, and `agents status claude` in a sandbox starting the sandbox's stand-in and, with `FORMMCP_CLAUDE_BIN`, the chosen one. The in-process tests in `core/tests` still never ask for Claude Code.

### programs.rs, clients.rs · Claude Code is found the way the family finds it
- refers-to: core/src/programs.rs :: find, find_with, override_var, known_dirs, shell_dirs, session_shell, child_path, command, NO_SHELL · core/src/clients.rs :: which, state, write, remove · cli/src/main.rs :: help
- kind: fix
- logged: v0.12.0 · 2026-11-19

The one agent program formMCP looks for on disk and starts is `claude` (`claude mcp get|add|remove`); Codex, Cursor and Antigravity are files only. `clients.rs` looked on the PATH formMCP was started with and nowhere else, so a window opened from the Dock, the Start menu or a desktop launcher, whose PATH is short, said Claude Code was not installed. `programs.rs` follows FormPortal's finder (`formportal/core/src/programs.rs`, the same folder lists, shell question and child PATH) in the order the family's Python finder uses: `FORMMCP_CLAUDE_BIN` when it names a file that can run (`override_var`; there is no setting in the window), the PATH formMCP was started with, the known install folders (`known_dirs`: `~/.local/bin`, `~/.claude/local`, `~/.claude/bin`, the npm, Volta, asdf, mise, nodenv, bun, yarn, cargo and nix folders, every nvm node newest first, pnpm and fnm, Homebrew's folders, `/usr/local/bin`, `/snap/bin`; on Windows the npm, pnpm, Volta, WinGet, `Programs\claude` and nodejs folders), then the person's shell PATH. The shell (`$SHELL`, else zsh on macOS and bash elsewhere) is started once per process as a login, interactive shell, only when the earlier places did not have the program or when the program is about to be started, has `SHELL_LIMIT` (3 s) to answer, and is one of zsh, bash, fish, ksh, sh, dash by name or it is not started at all; what its profile prints around the marked PATH is ignored; fish gets its own way of joining PATH. `FORMMCP_NO_SHELL_PATH` set to anything skips the shell; Windows never asks one. A file must be a regular file with a run bit (any file on Windows, where `.exe`, `.cmd` and `.bat` are tried). `command` starts the found program with PATH made of its own folder (and the folder its link points into), the shell's PATH, the known folders that exist, then formMCP's own PATH, so a `claude` that is a node script finds the node beside it. `reach.rs` still finds FormPortal's program on PATH or by `FORMPORTAL_BIN`: that is not an agent program and is unchanged. Differences from FormPortal's file, on purpose: the override variable, the order (known folders before the shell, so the shell is not started when it is not needed to find the program), fish, `.bat`, `~/.claude/bin` and `Programs\claude`. Seen through `formmcp-cli agents status claude` with stand-ins named claude and a stand-in shell named bash, in a scratch home: nothing anywhere and the shell switched off (not installed, shell not started); only on the shell's PATH (found, one shell start); a known folder before the shell; PATH before a known folder; the override before PATH; an override that cannot run falls through to PATH; a shell with an unknown name is not started; the started stand-in's PATH began with its own folder. The real Claude Code was not started. Not run on Windows or macOS.

### clients.rs, cli main.rs · Antigravity is the fourth client
- refers-to: core/src/clients.rs :: Client::Antigravity, CLIENTS, antigravity_config, antigravity_older, json_config, older_seen, state, write, remove, connect · cli/src/main.rs :: help, agents · core/tests/host_files.rs
- kind: feature
- logged: v0.12.0 · 2026-11-19

`Client` gains `Antigravity` (label "Antigravity", parsed from `antigravity` or `agy`, the name of Google's program), and `CLIENTS` holds four. Its file is `~/.gemini/config/mcp_config.json`, the global file Google documents for the Antigravity IDE and CLI, with the same `mcpServers.<name> = { command, args, env }` shape Cursor's file has, so it goes through the code that edits Cursor's file (`json_config` picks the path): plain JSON only, only the `formmcp` value changes, every other byte stays, the edit is checked before it is saved, a copy is kept beside the file, the write is a rename, and a connect that changes nothing writes nothing. An entry named `formmcp` that formMCP did not write is `taken` and left alone. Guides for earlier versions of the program name `~/.gemini/antigravity-cli/mcp_config.json`: formMCP never reads or writes that file; when it exists and the documented one does not, `state` says so in `note` ("an older Antigravity file ... was seen and left alone; formMCP writes ..."), and `connect` carries the same note on the answer of the connect that creates the documented file (`older_seen` is read before the write). formMCP does not look for the `agy` program at all, as it does not for Codex or Cursor: it writes the file whether or not the program is installed. No `agy mcp` command is used. Seen with a scratch home through `formmcp-cli agents status|install|remove antigravity`: a fresh home, a file holding two other servers and two other top-level keys (remove gave the file back byte for byte), a second install (same modification time, no new file), a foreign `formmcp` entry, and the older file alone. The real Antigravity was not run, and nobody has seen it read the file formMCP writes.

## v0.11.0 · gateway wave 1 {#v0-11-0}

### mcp.rs, settings.rs, cli main.rs · formMCP's own answers are sent once, as text
- refers-to: core/src/mcp.rs :: answer (tools/call, Outcome::Mine) · core/src/settings.rs :: Settings.structured · cli/src/main.rs :: structured
- kind: change
- logged: v0.11.0 · 2026-11-18

Every answer formMCP builds itself (family_apps, suggest_app, app_tools, app_resources, app_prompts, get_app_prompt, extensions_list, extension_command, demo_open) carried the same JSON twice, as a text block and as `structuredContent`. formMCP declares no `outputSchema` on any tool, so the MCP rules do not ask for the structured copy, and every client reads the text. The answer is now the text block only. The setting `structured` (settings.json, off by default, `formmcp-cli structured on|off`) adds the copy back for a client that wants it. Results passed through from an app (`call_app`, `<id>__<tool>`, `read_app_resource`) are unchanged. Measured with `formmcp-cli mcp` over stdio and a stand-in app of 41 tools through FORMMCP_DEV_ROOTS, bytes of the whole reply line: family_apps 10319 before, 5515 after; app_tools 28357 before, 15320 after; with `structured on` both are back to 10319 and 28357. `an_app_that_writes_bytes_that_are_not_utf8_still_answers` read `structuredContent`; it now parses the text. Test: `own_answers_are_sent_once_as_text_unless_the_structured_copy_is_on`. The TypeScript port in `demos/connect` still shows both, as a simulation.

### mcp.rs · a failed app start is remembered for 60 seconds
- refers-to: core/src/mcp.rs :: Gateway.failed, Gateway::server, START_RETRY, start_app_server
- kind: fix
- logged: v0.11.0 · 2026-11-18

A start that failed was only written to the activity log, so every new call in the same process waited out the same failure again (up to the whole start limit for an app that never answers). `Gateway` now keeps the last failed start per app with its time (`failed`). Inside `START_RETRY` (60 s) `server` answers at once with the same error plus "(formMCP will try to start <App> again in N s)", N rounded up; after it, the next call tries again; a successful start removes the entry. Only a failure of the launch itself is remembered (the `start` stage: could not spawn, exited, or did not answer in time), which `start_app_server` now marks with the second half of its error. A refused file check, a keychain error, an app with no MCP server or one that cannot be reached answer at once anyway and are not remembered, so a person who records the files again or installs the app is not kept waiting. The memory is per process: a new stdio process (a new agent task) starts with none; HTTP shares one gateway, so its sessions share it. A start begun early by the `session` policy that failed is remembered the same way when its result is taken. Checked with `formmcp-cli mcp` over stdio and stand-in launchers through FORMMCP_DEV_ROOTS: one that never answers, with FORMMCP_START_TIMEOUT=4, took 4.0 s, the second call 0.0 s with "again in 60 s"; one that exits took 0.01 s then 0.0 s; after replacing the launcher with a working one, a call 30 s later still got the remembered error, a call 61 s later started the app and listed its 41 tools. Test: `a_failed_start_is_remembered_and_answered_at_once`.

### child.rs · an app has 120 seconds to start by default
- refers-to: core/src/child.rs :: start_timeout · cli/src/main.rs :: help · .docs/wiki/Agents.md
- kind: change
- logged: v0.11.0 · 2026-11-18

The default wait for an app's `initialize` drops from 600 s to 120 s, so a task that reaches an app that will never answer learns it in two minutes, not ten. The per-call limit stays 900 s; `FORMMCP_START_TIMEOUT` and `FORMMCP_CALL_TIMEOUT` still override both. The CLI help and the wiki's Agents page say 120. Not changed: `startup_timeout_sec = 600` in the Codex entry `clients.rs` writes, and in this repo's `.codex/config.toml`, is how long Codex waits for formMCP's own handshake, which never waits on an app (a `session` start runs on its own thread), so it is not the app start limit. Checked with `formmcp-cli mcp` over stdio and a launcher that never answers: with no override, app_tools failed after 120.01 s "did not answer initialize within 120 s"; with FORMMCP_START_TIMEOUT=5 after 5.01 s; FORMMCP_CALL_TIMEOUT=2 on a 5 s stand-in tool failed after 2.02 s.

### mcp.rs, http.rs · one slow app call no longer holds up every HTTP session
- refers-to: core/src/mcp.rs :: Pool, Shared, lock, Gateway::session, Gateway::absorb, Gateway::server, running_labels, start_early, sweep_idle, running_apps, start_app, exposed_tools, suggest_app, family_apps, app_tools, app_resources, read_app_resource, app_prompts, get_app_prompt, call_app · core/src/http.rs :: handle (POST)
- kind: fix
- logged: v0.11.0 · 2026-11-18

`handle` held the one `State` lock from before `mcp::answer` until after it, so a 900 s app call in one session made every other request on the port wait, `family_apps` included. The running app servers, the early starts, the failed starts and the last-used times now live in a `Pool` behind its own mutex, shared by `Arc`, and each app server is its own `Arc<Mutex<AppServer>>`. For each POST, `handle` takes the `State` lock only to read the session and make a request gateway with `Gateway::session` (a copy of the family, places and settings that shares the pool), answers with no lock held, then takes the lock again to fold the catalogue and the settings back with `Gateway::absorb` and record a new session. The client is now set on the request's own gateway, not on the shared one. `server` holds the pool lock only to look up, take an early start or read a remembered failure; a start runs outside it, and if two requests started the same app at once the first one stored is kept and the other process is dropped. A call holds only its app's own lock, released before the after hook runs, so calls to one app still run one at a time (an `AppServer` reads its replies in order) while other apps and formMCP's own tools answer at once. The stale check and the idle sweep use `try_lock` and leave a server alone while a call holds it. stdio uses the same code with no other thread, so it behaves as before. Checked with `formmcp-cli serve` and two HTTP sessions against stand-in apps through FORMMCP_DEV_ROOTS, a 6 s call running in session a: before the change family_apps in session b answered after 5.53 s; after it 0.02 s, a call to another app 0.05 s, a call to the same app 5.53 s (it waits for that app), and the slow call itself 6.1 s. stdio: app_tools, call_app, read_app_resource, get_app_prompt, app_resources and app_prompts answered as before. No automated test: `Http::start` in cli/tests/support passes no dev roots; the case is written in the sidecar test plan.

### catalog.rs · the signed catalogue can mark an app unreleased
- refers-to: core/src/catalog.rs :: merge
- kind: fix
- logged: v0.11.0 · 2026-11-18

`merge` set `released` to `released || app.released` for an app the bundled list already had, and every bundled app is `released: true`, so a catalogue that listed an app with no channel (not released, or its releases dropped) could never say so: suggest_app kept offering "install it with FormPortal". The catalogue's word now wins for every app it lists (`released` is true when it has a channel), as it already did for name, kind, summary, state, version and mcp. An app the catalogue does not list keeps the bundled value, and a catalogue that is not used (unsigned, wrong key, unreadable) changes nothing. Checked with `formmcp-cli apps` and `mcp` and an unsigned fixture allowed by FORMMCP_ALLOW_UNSIGNED, formpdf with no channels and formvis with stable 2.0.0: before, formpdf read released true and suggest_app said to install it; after, released false and "FormPDF is not released yet (prelaunch).", formvis still released, and with no catalogue both bundled flags true. Test: `a_signed_catalogue_can_mark_a_bundled_app_unreleased`.

### mcp.rs · before and after hooks see resource reads and prompts
- refers-to: core/src/mcp.rs :: hooked, call_app, read_app_resource, get_app_prompt · .docs/wiki/Agents.md
- kind: fix
- logged: v0.11.0 · 2026-11-18

Only `call_app` (and always-shown tools, which go through it) ran the before and after hooks, so a before hook that guards what an agent may send to an app never saw `read_app_resource` or `get_app_prompt`. The hook code moved out of `call_app` into `hooked`, which runs the before hook, starts or reuses the app, runs the request under the app's lock, notes a changed tool list for an always-shown app, and runs the after hook; all three use it. The event gains `call` (the formMCP tool) and names its subject as `tool`, `uri` or `prompt`; `arguments` is the tool's or the prompt's arguments, or `{uri}` for a read, with secrets hidden as before. A read or prompt refused by the hook is a tool error with the hook's reason, like a call. The wiki's Agents page lists the fields. Checked with `formmcp-cli mcp` over stdio, a stand-in app and a Python hook that records its input and refuses prompts: before the change the hook saw only the call_app; after it, the before and after events of call_app and read_app_resource, and the before event of get_app_prompt, which was refused with "prompts are not allowed here". Test: `the_before_hook_sees_resource_reads_and_prompts`.

### suggest.rs · suggest_app stems words, weighs rare words up and breaks ties by kind
- refers-to: core/src/suggest.rs :: KIND_WORDS, stem, points, suggest
- kind: fix
- logged: v0.11.0 · 2026-11-18

`close` matched two words of four letters or more with the same first five, so "convert" matched "conversation" in the chat words and Format scored for an encoding task, and ties went to the alphabetically first id, so FormCut beat the photo apps for a film look and FormPath beat FormVFX for an animated sting. Now: `stem` strips a plural s (not ss), then one of -ing, -ion or -ed (when at least three letters remain, then a doubled final consonant other than l, s or z), then a final e on a word of five letters or more, and words match when their stems are equal; no prefix rule. `points` gives 5 for the app's id, app or display name, 2 for the app's kind or any word in its kind's list (so "slide" counts as much as the kind "notes"), 1 for a word of its name, id or summary. Each task word is weighted 1 + ln(apps / apps it matches), so a word that fits one app counts more than one that fits many; the score shown is the weighted sum times ten, rounded. Ties go to more kind-word hits, then released, then id. Word lists: encoder gains mov, mp4, mkv, webm, avi, h264, 264, h265, 265, hevc, av1, prores, mp3, wav, flac and aac; photo gains film, look, preset and grain (film looks are a photo grade); motion gains sting, ident, intro, outro, bumper, chroma, key, greenscreen, roto and rotoscope. No model call and no new crate. Ranks of the expected app with `formmcp-cli suggest` on the bundled list, before then after: redact emails in a contract (formpdf) 1, 1; hum out of a podcast (formwav) 1, 1; green screen and motion blur (formvfx) 1, 1; duplicate photos (formlit or formdam) 1, 1; holiday photos like film (formlit or formvis) 3, 1; animated logo sting (formvfx) 2, 1; meeting notes into a slide deck (formslide) 2, 1; MOV to H.264 MP4 (formencoder) 3, 1. Fifteen other tasks written for the check (silences out of an interview, background off a product photo, a blog landing page, a budget spreadsheet, sign a pdf form, compress videos for the web, a print poster, a 3d character, noise off a voice recording, a vector icon set, captions on a reel, a markdown journal, a moodboard, a docx report, a title with keyframes) all rank the fitting app first; before, "compress these videos for the web" did not list FormEncoder in the top three. Still missing: "for the web" (a target, not the product) ties FormEncoder with FormWeb and the id breaks it; phrases are not read as one ("green screen" counts as two words, and a lone "key" is only in the motion list); words no list holds ("hum", "duplicate", "email") score nothing, so those tasks rank on their other words; no preference for the output noun ("into a deck", "to MP4"). The TypeScript copies in `demo/` and `demos/connect` keep the old rules. Test: `suggest_puts_the_app_that_fits_first`.

### README, wiki Architecture, formmcp-harness skill · formMCP serves 11 tools
- refers-to: README.md :: Everything in the box · .docs/wiki/Architecture.md :: mcp.rs paragraph · .claude/skills/formmcp-harness/SKILL.md :: The tools
- kind: docs
- logged: v0.11.0 · 2026-11-18

`tools()` in mcp.rs lists 11 tools and `tools/list` from `formmcp-cli mcp` returns those 11, but the README's box, the wiki's Architecture page and the skill's tool table said 8. The three left out were `extensions_list`, `extension_command` (v0.6, formMCP's own extensions) and `demo_open` (v0.10.0). The README names all 11, the wiki says eleven and what the three are for, and the skill table gains a row for each (the skill already described them in prose below). The test name `stdio_initializes_and_lists_its_eight_tools` still says eight; it checks all 11 and was not renamed.

### setup/family.py, family.rs · the family list is generated from the family spec
- refers-to: setup/family.py :: build, main · core/src/family.rs :: Source, Family::describe_source
- kind: change
- logged: v0.11.0 · 2026-11-19

The owner decided that the gateway's list of apps comes from the family spec that nodemode-dev/formadaptor builds (docs/SPEC.md and docs/TARGETS.md there), so the list cannot drift from the apps. `setup/family.py --family PATH` replaces `--compiler PATH` and reads the spec instead of a formcompiler checkout; run as `python3 -I`, standard library only, no network, deterministic. `--check` writes nothing, exits 0 when `core/data/family.json` equals what would be written, and exits 1 naming the file when not; an unreadable or wrong spec exits 2, so a failure to read is never mistaken for drift. Only entries with `"public": true` are written; an entry with `"public": false` is never read past that flag, so nothing about a private app reaches the file. formMCP itself is still left out of its own list. Fields come from the spec: `launcher` as given (it was `build.cli`, else the registry name), `mcp` from `agents.mcp`, `released` is true when the app has a published release (it was the registry's `enabled`), `repository` stays the https address. `source` records the registry version the spec was built from as `version` and no longer records formcompiler's HEAD commit, which made `--check` fail on every registry commit. The loader's `Source` lost its `commit` field and `describe_source` reads "bundled list from <repository> <version>"; the window's footer, the demos' `sourceText` and the shim's `source` line did the same. The `generated` time and `content_sha256` of the spec are never copied. The built demo pages under `demo/assets` and `demos/connect/assets` still carry the old list and the old source line until they are rebuilt with the release. The test `with_no_catalogue_the_bundled_family_is_listed_with_its_flags` pinned the list at 24 apps, a number the spec now moves; it compares every id and flag with the bundled file already, so the pin became "the list is not empty".

### family.json · four apps are no longer offered because their repositories are not public
- refers-to: core/data/family.json :: apps
- kind: change
- logged: v0.11.0 · 2026-11-19

Regenerated with `python3 -I setup/family.py --family` from the sample spec, with no other change. FormPromo, FormSculpt and FormSurface are `"public": false` in the spec, and FormRanker is not in the spec at all (the spec lists enabled registry entries). `family_apps`, `suggest_app`, `app_tools`, the window and the demos no longer offer them, and `formmcp-cli apps` lists 22 apps instead of 26 (24 before the previous commit, which added FormExt and FormTools). An agent that names one of them gets "there is no Form app". Nothing about a private app is written to the file. The demos' sample settings in `demos/connect/src/shim.ts` still name some of the four in their off lists; that file was not changed here.

### setup/family.spec.json, ci.yml · the spec is kept and the check runs in CI
- refers-to: setup/family.spec.json · .github/workflows/ci.yml :: scripts, Family list matches the family spec
- kind: decision
- logged: v0.11.0 · 2026-11-19

formadaptor's contract says a target runs its own `--check` in CI against the spec it last committed. The copy is `setup/family.spec.json`, byte for byte the spec the list was generated from (the sample spec for now; the first spec that formadaptor publishes replaces it). It holds the spec's private entries as the spec publishes them, `{"id": ..., "public": false}`, and nothing else about them; the generator never writes them to `core/data/family.json`. The `scripts` job runs `python3 -I setup/family.py --family setup/family.spec.json --check`, with no new action. The open point that stood here (a proposal that changes `core/data/family.json` would leave a hand-copied spec old) is closed by the next entry: the generator keeps the copy itself.

### setup/family.py, cli/tests/family_generator.rs · the generator keeps the spec it generated from
- refers-to: setup/family.py :: KEPT, main · cli/tests/family_generator.rs · .github/workflows/ci.yml :: scripts, Family list matches the family spec
- kind: decision
- logged: v0.11.0 · 2026-11-18

The family decided that the generator keeps the copy, so no person or bot copies a spec by hand and a bot's pull request carries a copy that matches its list. `python3 -I setup/family.py --family PATH` writes `core/data/family.json` and, only when that output differs from what is committed, also writes the given spec, byte for byte, to `setup/family.spec.json` (not when PATH is that file, and not when the bytes already agree). When the output is unchanged it writes nothing at all and prints "left alone", so a change elsewhere in the spec (the `generated` time, `content_sha256`, a licence, a release date of an app) gives no diff in this repository. `--check` is as before: writes nothing, exit 0 or 1; a spec that cannot be read or used exits 2. CI is unchanged: it checks the committed list against the kept copy and fetches nothing. Run in a temp copy of the repo outside the tree, with `git status --porcelain` after each: a spec that changes one app's summary, `--check` first: exit 1, no change; written: ` M core/data/family.json` and ` M setup/family.spec.json`; then `--check` against the kept copy: exit 0. The same spec with another `generated`, `content_sha256`, licence and site (fields the list does not use), `--check` then write, then written again: exit 0, "unchanged ... left alone", status empty each time; the first spec again: also empty. A missing spec: exit 2, nothing written. Tests in `cli/tests/family_generator.rs` (3, each runs python3 on a temp copy of `setup/family.py`, the kept spec and the list): the committed list equals what the kept spec generates and `--check` writes nothing; the spec is kept only when it changes the list (the cases above); an unreadable spec exits 2 and writes nothing. They need `python3` on the PATH, as CI's `scripts` job already does. Still open for formadaptor: `setup/family.spec.json` must be added to the formmcp `files` in its targets.json, or the contract's "only the files declared" rule rejects a proposal that carries the refreshed copy; with it, a bot proposal is one commit with both files.

### README.md · the test count
- refers-to: README.md :: Everything in the box (Tested)
- kind: docs
- logged: v0.11.0 · 2026-11-18

The README said 30 Rust tests. Counted from source (`#[test]` in core/tests and cli/tests, none in src) there are 47, and `cargo test --locked -p formmcp-core -p formmcp-cli` reports 47 passed, 0 failed (44 before the generator tests, 3 after). The tools were counted again the same way: `tools()` in core/src/mcp.rs names 11 and `const TOOLS` in cli/tests/mcp_stdio_and_http.rs lists the same 11; the README, the wiki's Architecture page and the skill's table already said 11. No document states an app count.

### family.rs · the source line names the repository only
- refers-to: core/src/family.rs :: Source, Family::describe_source · docs/EXTENSIONS.md :: the snapshot example
- kind: change
- logged: v0.11.0 · 2026-11-19

The registry version in `source` moved with every release of formcompiler, also with releases that change nothing the gateway shows, so the line "bundled list from <repository> <version>" was a number that said nothing about the list. `Source` now holds `repository` only and `describe_source` reads "bundled list from <repository>", with the catalogue note after it as before. serde ignores a field it does not know, so a list that still carries `version` loads the same; this lands before the generator stops writing it, and each commit builds. Chosen over reading the version from `setup/family.spec.json` at build time: the kept copy is only rewritten when the list changes, so the number shown would be the registry release of the last list change, not the current one, and a reader would take it for stale. Which registry release last changed the list is still on record, in the kept spec's `source.registry_version`. The window's footer, the demos' `source` strings and the example in docs/EXTENSIONS.md say the same. Checked: `formmcp-cli catalog` offline with an empty home prints "bundled list from nodemode-dev/formcompiler; the catalogue was not used: no copy kept by FormPortal".

### setup/family.py, family.json · the list carries no registry version
- refers-to: setup/family.py :: build · core/data/family.json :: source · cli/tests/family_generator.rs :: the_spec_is_kept_only_when_it_changes_the_list
- kind: fix
- logged: v0.11.0 · 2026-11-19

The generator copied the spec's `source.registry_version` into the list as `source.version`. That number moves with every release of formcompiler, also when the release changes nothing the gateway shows (0.16.0 to 0.16.1 registered one app that is not public). So `--check` against the newer spec exited 1, and the family's automation would have proposed a change here, and a new formMCP release, at every compiler release. The rule now: the list changes only when something the gateway uses changes. `source` is exactly `{"repository": "<owner>/<name>"}`, the registry's repository as the spec gives it, and nothing else; the spec's `registry_version`, `generated` and `content_sha256` are never copied. This replaces the sentence in the family spec entry above that says `source` records the registry version. `build` asks the spec for `source.repository` only, since it is all it reads from `source`. What the list was generated from is still on record: `setup/family.spec.json`, which the generator rewrites only when the list changes, holds the registry version of that spec. `format_version` stays 1: the file is read only by this repository (the engine, the window, the demos), and the loader was changed first. Regenerated with `python3 -I setup/family.py --family setup/family.spec.json`; the diff is the one `version` line, and the kept copy was left alone. Run in a temp copy outside the tree: `--check` against the kept copy exits 0; against a spec with registry 0.16.1, one more app that is not public and the same public apps, `--check` exits 0 and writing changes neither file; against that spec with one public app renamed, `--check` exits 1 naming the list, and writing changes the list (one line) and the kept copy (byte for byte the new spec). The test's unused-field spec gained a new registry version and an entry that is not public.

## v0.10.4 · other tools' config files are really left intact {#v0-10-4}

Post-merge QA of v0.10.3 found three ways the claim "host config files are never corrupted or taken over" still failed. Each fix has a test in `core/tests/host_files.rs` (seven tests, every one run first against the v0.10.3 sources, where all seven failed). The tests point HOME, USERPROFILE and CODEX_HOME at a temp dir, assert the config path is inside it before any change, and hold one lock because those variables are process-wide.

### clients.rs · a header inside a multi-line string is not a section
- refers-to: core/src/clients.rs :: toml_close, toml_scan, toml_lines, toml_section
- kind: fix
- logged: v0.10.4 · 2026-11-11

`toml_section` read config.toml line by line and took any line that looked like `[mcp_servers.formmcp]` as a header. In `note = """` ... `"""` (or `'''`) that line is string content: the status read Connected, `agents install codex` replaced the lines from it to the end of the string, the closing `"""` included, and tomllib then failed "Unterminated string". `toml_lines` now walks the text once and marks each line that starts inside a multi-line basic or literal string (`toml_scan` follows single-line strings, comments and escapes in basic strings; `toml_close` takes a closing run of up to five quotes, as TOML allows). Such a line is never a header and counts as content, so a formmcp section that itself holds a multi-line string is replaced whole. The QA repro now reads Not connected, Connect appends a section after the string, tomllib parses the result with the string kept, and Remove takes the section out again. Tests: `codex_header_text_inside_a_multi_line_string_is_not_a_section` (both quote kinds), `codex_section_holding_a_multi_line_string_is_replaced_whole`.

### clients.rs · a config.toml that is not valid TOML is refused, and every Codex edit is checked
- refers-to: core/src/clients.rs :: toml_doc, toml_entry, toml_scalar, toml_table, toml_json, toml_rest, toml_checked, state, write, remove · core/Cargo.toml · NOTICE.md
- kind: fix
- logged: v0.10.4 · 2026-11-11

v0.10.3 said a file it cannot edit is refused, but nothing parsed the file: `[mcp_servers.other` (no closing bracket) got formMCP's section appended and read Connected. config.toml is now parsed with toml_edit 0.25 (parse feature only; it was already in Cargo.lock, MIT OR Apache-2.0, row added to NOTICE.md) after dropping a byte order mark. A parse error is returned as "<path> is not valid TOML (line N: <message>); not changed" by `write` and `remove`, and shown as the note with Not connected by `state`. The parsed document also replaces the line scanners `toml_declares`, `toml_command` and `toml_string`: an entry exists when `mcp_servers.formmcp` is in the document in any form, and it is formMCP's when its `command` passes `ours` and its section is one `toml_section` can edit, else Taken. The text editing stays line based so comments and layout outside formMCP's section are kept as before. Before saving, `toml_checked` parses the new text and refuses unless it is valid, `mcp_servers.formmcp.command` is the launcher written (absent after Remove), and the rest of the document, read into plain values with formMCP's entry and an emptied `mcp_servers` dropped, equals the old one; so a scanner mistake can no longer reach the disk. toml_edit reads TOML 1.1, a little more than Codex's parser accepts; such a file would already fail in Codex. Test: `codex_config_that_does_not_parse_is_refused_and_left_alone` (error, file unchanged by content, no backup or other file added, status note).

### host_json.rs, clients.rs · Cursor edits change only the formmcp entry
- refers-to: core/src/host_json.rs :: object, set, remove, insert, render, layout · core/src/clients.rs :: cursor_data, cursor_checked, write, remove · core/src/lib.rs
- kind: fix
- logged: v0.10.4 · 2026-11-11

mcp.json was parsed into a serde_json `Value` (a sorted map, since `preserve_order` is off) and written back with `to_string_pretty`, so every Connect and Remove sorted keys, re-indented to two spaces, wrote `1.50` as `1.5` and decoded `é`; other entries kept their meaning but not their bytes. Turning `preserve_order` on would have changed key order for every serde_json map in the workspace and still lost indents, numbers and escapes, so it was not used. The new private module `host_json` finds byte spans in the already validated text: the root object, `mcpServers` and the `formmcp` member (the last one when a key repeats, as serde_json does). `set` replaces only the value of an existing entry, or inserts a member after the last one using the same separator and `key: ` spacing as that member; `remove` cuts the member with one adjacent comma, or empties the object when it was the only member. The entry is rendered with the file's indent unit (the first root member's leading whitespace), continued at the member's own indent, on one line when the neighbours are inline or the file is compact, with CRLF when the file uses it; a byte order mark is kept. A file that is empty or blank is still written whole as before. `cursor_checked` parses the result and refuses unless it equals the expected value (the old value with formMCP's entry set or removed). Remove after Connect gives back the original bytes. Tests: `cursor_connect_and_remove_keep_every_other_byte` (four-space file, unsorted keys, `1.50`, `é`; text before and after the entry asserted exactly, second Connect writes nothing, Remove restores the file), `cursor_reconnect_replaces_only_the_formmcp_value` (tab indents, text either side of the old value kept), `cursor_compact_crlf_and_byte_order_mark_files_round_trip` (compact, CRLF, byte order mark, empty `mcpServers`).

### clients.rs · the Cursor status says why a file with comments is not connected
- refers-to: core/src/clients.rs :: cursor_unparsed, cursor_data, state
- kind: fix
- logged: v0.10.4 · 2026-11-11

Refusing an mcp.json with comments is kept (it is safe), but `state` read such a file as Not connected with no note, so the window gave no reason until Connect failed. `state`, `write` and `remove` now share `cursor_data`, and the message, in the status note and the Connect error alike, is "<path> is not plain JSON (<serde error>); formMCP edits only plain JSON and leaves a file with comments or trailing commas alone; not changed". Test: `cursor_file_with_comments_is_refused_with_the_reason`.

### host_json.rs, clients.rs · Remove gives back a Cursor file that had no mcpServers
- refers-to: core/src/host_json.rs :: cut, remove · core/src/clients.rs :: remove
- kind: fix
- logged: v0.10.4 · 2026-11-11 (review follow-up)

When Connect created `mcpServers` in an mcp.json that had none, Remove emptied the object and left `"mcpServers": {}`, so the claim "removing it gives back the file as it was before Connect" did not hold for that case. formMCP keeps no record of which file it created the key in, so `remove` checks the bytes instead: when formmcp is the only server, it cuts the whole `mcpServers` member from the root (`cut`, the same one-adjacent-comma rule as for a server) and keeps that result only if `set` on it, with the entry as it stands, gives back exactly the current text, which is what Connect would have written into that file. Otherwise it empties the object as before. `clients.rs` `remove` drops `mcpServers` from the expected value only when the object is empty and the new text no longer has the key, so `cursor_checked` still compares every other setting. A file whose own empty `mcpServers` was laid out exactly as Connect writes it (for example compact and last) loses that empty key; the two cannot be told apart and the settings mean the same. Tests: `cursor_remove_gives_back_a_file_that_had_no_mcp_servers` (two-space with `2.50`, compact, CRLF with tabs, byte order mark with four spaces, `{}`; each compared byte for byte; on the previous sources the first shape ended in `"mcpServers": {}`), `cursor_remove_keeps_an_mcp_servers_object_the_person_wrote` (an `mcpServers` the person wrote first in the file is kept, empty). `clients.rs` `write`: `let list =launcher` spaced by hand; `cargo fmt` was not run because the workspace is not rustfmt-clean (`cargo fmt --check` reports differences in 31 files, 32 hunks in clients.rs alone).

Checked by hand with `formmcp-cli` built from these sources, run as `env -i HOME=<scratch>/home PATH=<scratch>/bin:/usr/bin:/bin` with a stub `claude` first on PATH, after confirming `agents status` named config paths inside the scratch dir: the multi-line string repro read Not connected, connected with tomllib parsing the result and the string kept, and was removed again; the unclosed-table repro was refused with "line 1: unclosed table, expected `]`" and its sha1 and folder were unchanged; a four-space mcp.json with `1.50` and `é` kept its other bytes on install and was byte-identical after remove; a file with a `//` comment showed the plain-JSON reason in the status and was refused. Not changed: `demos/connect` still holds the TypeScript port of the v0.10.3 logic (it simulates files in a virtual home and does not touch disk), and appending to a Codex file then removing leaves one blank line at the end, as before.

## v0.10.3 · other tools' config files are left intact {#v0-10-3}

### clients.rs · a Codex entry for formmcp is found in any TOML form, and one formMCP cannot edit is Taken
- refers-to: core/src/clients.rs :: toml_line, toml_key, toml_header, toml_section, toml_declares, state, write
- kind: fix
- logged: v0.10.3 · 2026-11-10

`toml_section` found formMCP's Codex section only when a trimmed line was exactly `[mcp_servers.formmcp]`. A header with a trailing comment, spaces inside the brackets, a quoted key, a UTF-8 byte order mark, or an entry written as `formmcp = { ... }` under `[mcp_servers]` or as a dotted key, read as Not connected, and Connect appended a second `[mcp_servers.formmcp]` table, after which Codex could not load its config.toml at all. Each line is now read through `toml_line` (byte order mark dropped, cut at an unquoted `#`, trimmed) and a header's key through `toml_key` (spaces and quotes removed) before it is compared, for the start and the end of the section. When no section header matches, `toml_declares` walks the file's keys with their table and reports any key that is `mcp_servers.formmcp` or below it; `state` then reports Taken and `write` refuses with "declares mcp_servers.formmcp in a form formMCP does not edit; not changed". Checked with `formmcp-cli` built from these sources (outside the repo, without the keychain's D-Bus backend, which is not installed here) on twelve sample files in a scratch `CODEX_HOME`: the commented, quoted, spaced, inline, dotted, top-level, byte order mark and subtable-only forms all read Taken and were left byte for byte, an own entry with a commented header read Connected and was rewritten as one table, and Python's tomllib parsed every result that had no byte order mark.

### clients.rs · an entry is formMCP's only when its command is formMCP
- refers-to: core/src/clients.rs :: ours, toml_string, toml_command, state
- kind: fix
- logged: v0.10.3 · 2026-11-10

v0.10.2 stopped testing the line that names the server but still asked whether the rest of the entry contained `formmcp` in any case. `claude mcp get` ends with "To remove this server, run: claude mcp remove formmcp -s user", a Codex section's `[mcp_servers.formmcp.env]` subtable header sits in its body, and a foreign command such as `npx -y formmcp-server` or `/opt/FormMCP-proxy` contains the word, so a foreign entry still read Connected and Connect replaced it (Disconnect removed it). `ours` now takes only the command: its file stem, lowercased, must be `formmcp` or `formmcp-cli` (the `./formmcp` launcher, `formmcp.bat`, the CLI, a packaged `FormMCP.app/.../FormMCP` or `FormMCP.exe`), or it must equal the launcher formMCP would write. The command is read from the `Command:` line of `claude mcp get`, from the `command = "..."` key of the Codex section before any subtable (`toml_command`, `toml_string` for basic and literal strings), and from `command` in the Cursor entry. Checked with `formmcp-cli` built from these sources and Claude Code in an isolated scratch HOME (`env -i`): a user-scope `formmcp` running `npx -y formmcp-server` read Taken and survived `agents install claude`; formMCP's own entry with a `/opt/My Stuff/FormMCP.app/Contents/MacOS/FormMCP` launcher read Connected; a Codex section with an env subtable naming formmcp read Taken; a literal-string `formmcp-cli` command read Connected; a Cursor entry running `/opt/FormMCP-proxy` read Taken and one running `/x/formmcp` Connected.

### clients.rs, reach.rs · on Windows only runnable names are looked up on PATH
- refers-to: core/src/clients.rs :: which · core/src/reach.rs :: which
- kind: fix
- logged: v0.10.3 · 2026-11-10

Both `which` functions tried the bare name first on every platform. An npm-installed Claude Code on Windows leaves an extensionless sh shim `claude` beside `claude.cmd` in `%APPDATA%\npm`; the shim was returned, `Command::new` on it fails with OS error 193, so the state read Not connected and Connect always failed. On Windows `clients::which` now tries `.exe`, `.cmd`, `.bat` (Rust runs batch files with its own argument escaping) and `reach::which` tries `.exe`; elsewhere both try the bare name only. The choice is a `cfg!(windows)` expression, so the Linux build type-checks both branches; a Windows-target check could not finish here (ring needs a mingw C compiler, which is not installed), and nothing was run on Windows.

### clients.rs · a Codex or Cursor file that cannot be read is refused, not replaced
- refers-to: core/src/clients.rs :: read_host, state, write
- kind: fix
- logged: v0.10.3 · 2026-11-10

`write` read config.toml with `unwrap_or_default()` and mcp.json with a `_ => json!({})` fallback, so every read error counted as "no file yet". A Cursor file saved as Windows-1252 (an accented user name in a path; Cursor still reads it, Rust's `read_to_string` returns InvalidData) or a file the process may not read was replaced by one holding only formmcp, and every other server in it was gone, with only the `.bak-` copy left. `read_host` now returns an empty text only for NotFound and otherwise "<path>: could not be read (<error>); not changed"; `write` returns that error for Codex and Cursor, and `state` shows it as the note (the window's button title) with Not connected, so the person sees why Connect fails. `remove` was left as it was: it acts only on Connected, which needs a readable file, and writes nothing when the read fails. Checked with `formmcp-cli` built from these sources in a scratch HOME: a Cursor mcp.json holding a Latin-1 byte, and a config.toml that is a directory, both read Not connected with the note, `agents install` exited 1 with the message, the Cursor file was unchanged (sha1) and no backup was made; with the directory gone, Codex connected.

### hooks.rs · a backslash escapes only a quote or another backslash
- refers-to: core/src/hooks.rs :: split
- kind: fix
- logged: v0.10.3 · 2026-11-10

`split` treated every backslash as a POSIX escape, so a before or after hook set to `C:\Tools\check.exe` or `"C:\Program Files\Hook\check.exe"` became `C:Toolscheck.exe`; `hook_set` accepted it, the spawn then failed, and a failing before hook refuses every `call_app`. A backslash outside single quotes now escapes only a following `"`, `'` or `\` and is otherwise kept as written; a trailing backslash is kept instead of being an error, and a word that starts with a backslash now counts as a word (it was dropped before when nothing else followed it). Single quotes still keep everything literally. A UNC path still needs its leading `\\` written as `\\\\` or put in single quotes. `formmcp cli hook before <words...>` still joins its arguments with spaces, so a path with a space is passed as one quoted argument (`hook before '"C:\Program Files\x.exe" --flag'`). Checked with `formmcp-cli hook before` built from these sources in a scratch HOME: `C:\Tools\check.exe --x` gives `C:\Tools\check.exe`, `--x`; the quoted Program Files path keeps its backslashes and space; `a\"b` gives `a"b`; `x\\y` gives `x\y`; `trail\` gives `trail\`; an unclosed quote is still refused.

### clients.rs · Cursor's mcp.json may start with a byte order mark
- refers-to: core/src/clients.rs :: state, write, remove
- kind: fix
- logged: v0.10.3 · 2026-11-10

Windows editors and PowerShell 5.1's `Out-File -Encoding utf8` save mcp.json with a UTF-8 byte order mark, which serde_json does not skip. `state` read Not connected even with formMCP's entry present (so Disconnect was never offered) and Connect refused the file as invalid JSON. `state`, `write` and `remove` now parse the text after a leading U+FEFF; the file is written back without it, which Cursor reads the same. The invalid-JSON refusal now also says comments are not supported, since JSON with comments is the other common reason. Checked with `formmcp-cli` built from these sources in a scratch HOME: a mcp.json with a byte order mark and another server read Not connected, then connected with the other server kept; one with formMCP's entry read Connected and `agents remove` left only the other server; a file with a `//` comment was refused with the new message.

### clients.rs · the Codex section ends at its last line of content
- refers-to: core/src/clients.rs :: toml_section, write
- kind: fix
- logged: v0.10.3 · 2026-11-10

The section's range ran to the next table header, so the blank lines and comments just above that header (`# Context7: docs lookup` over `[mcp_servers.context7]`) counted as formMCP's, and every Connect on a connected Codex (which rewrites the section) and every Disconnect deleted them. `toml_section` now ends the range just after the last line since the header that is not blank or a comment (subtables of the section count as content), at the next header and at the end of the file. `write` puts a blank line after the new block only when what follows does not already start with one, so repeated Connects do not add blank lines. Checked with `formmcp-cli` built from these sources in a scratch `CODEX_HOME`: a file with formMCP's section and an env subtable, a blank line, the Context7 comment and its section was connected three times (identical file after the first, one formmcp table, tomllib parses it) and then disconnected, and the comment and the other section survived each step; a trailing comment at the end of the file also survived two Connects. The twelve sample files of the TOML-form fix above gave the same results as before.

### clients.rs · Codex and Cursor files are written whole, backups never overwrite each other, an unchanged file is left alone
- refers-to: core/src/clients.rs :: backup, save, write, remove
- kind: fix
- logged: v0.10.3 · 2026-11-10

`write` and `remove` used `fs::write`, which truncates the live config.toml or mcp.json first, so a killed process, a full disk or a power cut could leave another tool's config empty or cut short. Backups were named `<name>.bak-<seconds>`, so two edits in the same second (install then remove, a double click) overwrote the first backup with already-changed content, and every Connect on a connected client made a new backup even when nothing changed. `save` now writes a sibling `<name>.part-<pid>-<n>` and renames it over the file, the same pattern as `settings::write_private` but keeping the old file's permissions on Unix instead of 0600; it resolves a symlinked config first so a dotfiles link stays a link. `backup` names the copy with milliseconds and adds `-1`, `-2` while a name is taken. `write` returns before the backup when the new text equals the old. Checked with `formmcp-cli` built from these sources in a scratch HOME: install then remove on a 0600 mcp.json made two distinct backups, the first holding the original, and the file stayed 0600; a second install on a connected client added no file; a config.toml that is a symlink stayed a symlink with the change in its target; no `.part-` file was left. A same-millisecond collision was not forced; the loop is read, not run.

### formmcp, formmcp.bat · `mcp` passes its arguments, and `cli` and `family` pass more than nine
- refers-to: formmcp :: case mcp · formmcp.bat :: :mcp, :cli, :family
- kind: fix
- logged: v0.10.3 · 2026-11-10

Both launchers ran `formmcp-cli mcp` with no further arguments, so `./formmcp mcp --client codex` (the wiki's way to name the agent) served the session under the name from clientInfo, and per-agent switches and profiles applied to the wrong agent. cmd also exposes only `%1`..`%9`, so `formmcp.bat cli suggest ...` with more than nine words dropped the rest without a word. The bash `mcp` branch now shifts and passes `"$@"`. The bat's `:mcp` shifts and passes `%1`..`%9` (its options are short), and `:cli` and `:family` gather every remaining argument into `REST` with a `shift` loop that ends at the first empty argument, then run the program with `%REST%`; the loop runs outside any parenthesised block, so each `%1` is read at run time. CRLF endings kept (all 48 lines). The bash dispatch was run from a copy with a stub `formmcp-cli` that prints its arguments: `mcp --client codex` arrived as `mcp --client codex`, and an eleven-word `cli suggest` line arrived whole; `bash -n formmcp` passes. The bat was traced from cmd's parse rules and not run, there is no Windows host here; an argument that is itself `""` ends the loop early.

### settings.rs, cli · an imported profile stores each app under its id
- refers-to: core/src/settings.rs :: read_profile · cli/src/main.rs :: profile import · src-tauri/src/lib.rs :: profile_import
- kind: fix
- logged: v0.10.3 · 2026-11-10

`read_profile` checked each app with `known_app`, which callers answered with `Family::get`, and that matches the id, the app name or the display name in any case; but it kept the spelling from the file, while `is_off` and `hides_tool` compare exactly with the id. A profile with `"apps_off": ["FormVis"]` or `"hidden_tools": {"formVis": [...]}` was reported imported with nothing dropped and then did nothing. `known_app` now returns the app's id (`Option<String>`), and `apps_off`, `hidden_tools` and `start` are rebuilt keyed by that id; two spellings of one app in `hidden_tools` are merged. Both callers pass `|id| family.get(id).map(|a| a.id.clone())`. Checked with `formmcp-cli profile import` built from these sources in a scratch HOME: `apps_off` `["FormCel", "formcel", "Nope"]` became `["formcel"]` with Nope dropped; `hidden_tools` `FormPortal: [a]` and `formai: [b]` became `formai: [a, b]`; `start` `FormCel: keep` became `formcel: keep` and `FormVis` in `apps_off` became `formvis`; unknown apps and bad policies are still listed as dropped.

## v0.10.2 · the agent check no longer matches its own header {#v0-10-2}

### clients.rs · state tests the body of a Codex section and of `claude mcp get`, not the line that names the server
- refers-to: core/src/clients.rs :: state, ours, toml_section, connect
- kind: bugfix
- logged: v0.10.2 · 2026-11-10

`ours` asks whether a text contains `formmcp`, and both texts it was given began with the server's own name: `toml_section` returns a range that starts at the `[mcp_servers.formmcp]` line, and `claude mcp get formmcp` prints `formmcp:` first. So any server called formmcp read as formMCP's own, a foreign Codex or Claude Code entry was reported Connected instead of Taken, and `connect` (which writes on Connected and leaves Taken alone) replaced it. `state` now skips the first line of both texts and tests the rest (the command and args). Cursor already tested only the entry's value. `connect` and `remove` need no change, since they act on what `state` reports. Checked with the two functions run standalone: a foreign Codex section and a foreign `claude mcp get` body read as not ours, formMCP's own read as ours. The crate was not built here (libdbus is missing on the machine).

### clients.rs · ours matches formmcp in any case
- refers-to: core/src/clients.rs :: ours, state
- kind: bugfix
- logged: v0.10.2 · 2026-11-10

With the name line no longer tested, formMCP's own entry is recognised only by its command, and a packaged build's path (`/Applications/FormMCP.app/Contents/MacOS/FormMCP`) held neither `formmcp` nor `formMCP`, so it would have read as Taken and `connect` would never have refreshed or removed it. `ours` now lowercases the text once and tests `formmcp`. Checked with the functions run standalone on four cases: a foreign Codex section and a foreign `claude mcp get` body read as not ours; an own Codex section and an own Claude body with a `FormMCP.app` path read as ours. The crate was not built here (libdbus is missing).

### formmcp.bat · the cli, family and mcp branches run outside any parenthesised block
- refers-to: formmcp.bat :: :mcp, :cli, :family, the main flow's closing exit
- kind: bugfix
- logged: v0.10.2 · 2026-11-10

cmd expands `%1`..`%9` and `%errorlevel%` when it parses a whole parenthesised block, before any line in it runs. The `cli` and `family` blocks called `shift` and then used `%1`..`%9`, so `formmcp.bat cli list` handed `cli list` to the program, and every block's `exit /b %errorlevel%` (the `mcp` block too) returned the errorlevel from before the block ran, so a failed run exited 0. The three `if` lines now `goto` labels (`:mcp`, `:cli`, `:family`) placed below the main flow, whose lines run one at a time, so `shift` and `%errorlevel%` act at run time. The main flow ends with `exit /b %errorlevel%` after `cargo run` so it cannot fall into the labels. CRLF endings kept. Traced from cmd's parse rules; not run, there is no Windows host here.

## v0.10.0 · demo_open {#v0-10-0}

### mcp.rs, extensions.rs · the demo_open tool through the window's mailbox
- refers-to: core/src/mcp.rs :: tool list (demo_open), call ("demo_open") · core/src/extensions.rs :: request, window_command, ask_window · cli/tests/mcp_stdio_and_http.rs :: TOOLS
- kind: decision
- logged: v0.10.0 · 2026-11-09

Agents open one of formMCP's three demos with `demo_open {id}` (`window`, `connect`, `safety`). Opening a window is the shell's job and the MCP server runs in its own process, so the tool uses the mailbox extension commands already use: the waiting half of `request` became `ask_window`, and `window_command` sends a request with the id `formmcp` (the product id, which no extension can have) after the same open-window check. The tool is read-only in its annotations: a demo changes nothing. Unknown ids are refused before anything is written. The test's tool list gains the name. Not compiled or tested in this round (the shared machine ran out of disk); `cargo test --locked -p formmcp-core -p formmcp-cli` is the check before release.

## v0.9.0 · the extension host {#v0-9-0}

### extensions.rs · the resolver, ported line for line
- refers-to: core/src/extensions.rs :: portal_root, version_tuple, Extension, Extension::public, check, resolve, stamp, csp_for, file_for, headers_for · core/src/lib.rs
- kind: decision
- logged: v0.9.0 · 2026-11-07

The Form Extension Contract kit's `host/python/formext_host.py` in Rust, function for function and with the same refusal messages, so formMCP refuses an extension in the words every Python host uses. Python's `str()`, `repr()` and truthiness are kept where a message or a test depends on them (`py_str` gives `None` and `True`, `py_repr` single quotes, `or_value` is `x or default`), `[:80]` cuts by characters, `format_version` accepts what Python's `== 1` accepts, and `Path.resolve` plus `in parents` is `canonicalize` plus `starts_with` without equality. It follows the kit as updated by the round's lead at 07:47: a development extension's version comes from its manifest before any refusal, a non-object `entry` or `contributes` counts as missing, and a non-text `entry.ui` is refused with "its entry.ui is not a path inside the package". Checked against that Python module on the same folders: 9 refusal cases (API 2, native, minimum_app 9.1.0, entry.ui missing, `../` and null, id mismatch, no manifest, an unknown permission, another product with a development version) and the panel and command normalisation give identical `public()` rows. `portal_root` is the contract's (macOS prefers `studio.formai.portal` unless only `dev.formai.portal` exists); `reach::portal_root` now returns this one, so the install list and `verify` read FormPortal's folder by the same rule as `Portal::default_root` (FormPortal moved its macOS folder to `studio.formai.portal`, and the old `dev.formai.portal` alone missed every newer install).

### extensions.rs · serving, the window's mailbox, undo marks
- refers-to: core/src/extensions.rs :: PROTOCOL_BASE, HTTP_BASE, listing, stamp_value, parse_address, answer, Served, agent_rows, take, finish, request, window_open, settings_mark, settings_restore, save_download, open_portal
- kind: decision
- logged: v0.9.0 · 2026-11-07

`answer` serves one file for both routes: `formext://{id}/{version}/{path}` (on Windows Tauri's `http://formext.localhost/{id}/...`), and `/api/extensions/files/{id}/{version}/{path}` for the browser build. It percent-decodes each part (a NUL or bad escape is a 404), and every answer, 404 included, carries nosniff, no-store, CORP and `Access-Control-Allow-Origin: *`; HTML gets the CSP with BASE `formext://{id}/{version}/` for the protocol and `'self'` for the browser route. `PROTOCOL_BASE` is `formext:/` so `public()`'s `{base}/{id}/` reads `formext://{id}/`. http.rs is untouched: a sandboxed frame cannot send the access token, and the extension files are not MCP.

The MCP server runs in the agent's process (stdio) or in a thread of the window that shares nothing with the page, so `extension_command` reaches the window through files under `settings::dir()/extensions`: a request `requests/<rid>.json` (rid 24 hex characters, written whole then renamed), which the window takes within a second and deletes, and the answer `results/<rid>.json`. `take` also writes `window.alive`; a request is refused at once when that file is older than 5 s ("open FormMCP and ask again"), fails when the window stops taking for 10 s, and waits at most 300 s (a headless command may take 120 s plus the time the person needs for the consent dialog). Consent and the 120 s limit are the window's. `extensions_list` is answered by the engine with no window. `settings_mark` and `settings_restore` give the window a copy of settings.json and put it back, which makes an extension's `document.apply` one undoable step; the shell exposes them as window commands, not to extensions. `save_download` keeps the extension's file name minus path and reserved characters and numbers it like a profile export; `open_portal` hands `formai://extensions?product=formmcp` to the system's opener.

### mcp.rs, cli · extensions_list, extension_command, `extensions`, `extension`
- refers-to: core/src/mcp.rs :: tools, call · cli/src/main.rs :: extensions_command, HELP · cli/tests/mcp_stdio_and_http.rs :: TOOLS
- kind: decision
- logged: v0.9.0 · 2026-11-07

Two more tools for the contract's agent access; arguments are not logged (the usual `call` record names the tool only). `TOOLS` in the stdio and HTTP test now lists ten; no new test was written. The CLI's `extensions` prints the agent rows, `extension` runs a command through the window, and `extensions window|stamp|file|take|finish` are what the Vite plugin in `frontend/extensions-dev.ts` calls, so the browser build runs the same Rust resolver and file checks as the app. Built and tested here against a link-only libdbus shim (`cargo test --locked -p formmcp-core -p formmcp-cli`: all pass; clippy adds no warning).

## v0.7.5 · the catalogue from the public download store {#v0-7-5}

### catalog.rs, setup/family.py · dl.formai.studio
- refers-to: core/src/catalog.rs :: DEFAULT_CATALOG · core/src/suggest.rs :: PORTAL_PAGE · setup/family.py :: build, main · core/data/family.json · core/tests/catalog_default.rs · cli/tests/family_and_reach.rs
- kind: decision
- logged: v0.7.5 · 2026-11-02

`DEFAULT_CATALOG` was the `catalog` release on formcompiler's own GitHub page, a private repository that never serves the public. formcompiler's feed now copies the signed catalogue to its download store (formcompiler `docs/GO_PUBLIC.md` section 4), so the default is `https://dl.formai.studio/catalog/apps.json`, the same address FormPortal reads (`cli/src/ops.rs` and `frontend/src/bridge/tauri.ts` there). The signature is still `<url>.sig`, which the store serves beside it as `catalog/apps.json.sig`. `FORMMCP_CATALOG`, loopback http, files, `FORMMCP_OFFLINE` and FormPortal's kept copy are unchanged. The repositories moved to the `nodemode-dev` organisation: `PORTAL_PAGE`, the generator's `source.repository` and the docs say so, and `family.json` was regenerated from formcompiler 0.6.1 (f0e3201), which brings the new repository addresses, FormPromo and FormRanker (24 apps, so the count in `family_and_reach.rs` is 24) and the registry's current `released` flags. `catalog_default.rs` pins the default and its signature address.

### catalog_keys.txt · the production catalogue key
- refers-to: core/catalog_keys.txt · core/src/catalog.rs :: keys, verify · core/tests/catalog_keys.rs
- kind: decision
- logged: v0.7.5 · 2026-11-02

formcompiler's production catalogue key pair now exists (`scripts/catalog.py keygen`; the private seed is the formcompiler secret `FORMCOMPILER_CATALOG_KEY`). Its public half, `P3Cgp37EmB2jOBtTWRNFtO8xMq8hsb+Ii3U5+UrYNtY=`, is the one key line in `catalog_keys.txt`, the same line as FormPortal's and the other family readers', so a catalogue signed by formcompiler verifies and is used; before, every catalogue was refused with "this build trusts no catalogue key yet". `FORMAI_CATALOG_PUBKEY` still adds keys at run time. `catalog_keys.rs` checks that `keys()` holds it and that it is a valid Ed25519 point, and, with a test key from a fixed seed, that the compiled-in list plus that key verifies a signed body, that the production key alone refuses the test key's signature, and that a changed byte is refused. No production signature is in the tree, and the private half is never used.

## v0.7.4 · the test suite {#v0-7-4}

- refers-to: cli/tests/support/mod.rs, cli/tests/family_and_reach.rs, cli/tests/mcp_stdio_and_http.rs, core/tests/family_contract.rs, cli/Cargo.toml [dev-dependencies]
- kind: decision
- logged: v0.7.4 · 2026-10-26

`FAMILY_TEST_PLAN.md` P1 for formMCP. The tests drive the built `formmcp-cli` the way agents and the window do (the `apps`, `reach` and `http` commands, `mcp` over stdio, `serve` over HTTP), each in a sandbox whose environment is cleared and then set: `HOME`, `FORMMCP_HOME`, `FORMPORTAL_ROOT` and the XDG folders inside a temporary folder, `PATH` holding only the sandbox's own `bin`, and `FORMMCP_CATALOG` pointing at a file that is not there unless the test writes one, so nothing reaches the network or the person's settings, keychain token or FormPortal. Catalogues are signed in the test with keys from fixed seeds and trusted through `FORMAI_CATALOG_PUBKEY`; `base64` and `ed25519-dalek` are dev-dependencies of the cli for that (already in the lock through core, so no new crate). Apps are made reachable with fakes: an `installed.json` and a `formportal-cli` script in the sandbox for the FormPortal route, a launcher script in a dev root for the dev route; a launcher that exits at once proves a dead app server fails within seconds although `FORMMCP_START_TIMEOUT` is 600. The plan's "reachability probes only loopback" is covered where formMCP makes requests at all, the catalogue fetch: plain http to a non-loopback address is refused before any request. The 22 apps and their MCP flags are read from `core/data/family.json` itself, the generated list, so the test checks that formMCP serves what it bundles; the count is asserted too, so a list shrinking unnoticed fails. `family_contract.rs` is the formai_dev template with this repo's version sites (the workspace version, tauri.conf.json, package.json, the README badge, the wiki Home). Proven on a copy of the tree: accepting any token, dropping the Host or the Origin check, accepting any signature, allowing an unsigned catalogue always, listing formMCP itself, counting beta installs and starting an app with no MCP server each fail the suite.

## v0.7.1 · the file check against FormPortal's record {#v0-7-1}

### verify.rs · FormPortal's files record first
- refers-to: core/src/verify.rs :: PortalVersion.files, PortalFiles, portal_files, check
- kind: decision
- logged: v0.7.1 · 2026-10-25

FormPortal 0.46.0 writes `<version>.files.json` (format `formportal-files`) at install and names it as `files` in `installed.json`. When it is there, `check` compares the install with it, before and instead of formMCP's own record, and returns outcome `formportal`; that closes the gap 0.7.0 left (a change before formMCP's first start). A record for another app or version, or one that cannot be read, refuses rather than falling back, since a wrong record is itself a sign of tampering. `--trust` and Record again do not override it: the remedy is FormPortal's reinstall or repair. Without `files` (FormPortal before 0.46.0) the 0.7.0 first-start record is used. Checked on a FormPortal 0.46.0 install built from formcompiler 0.4.2's `form-app.json`: clean (formportal, 4 files), a changed and an added file before any start refused, a record naming 9.9.9 refused, `files` removed from `installed.json` gave `baseline`.

## v0.7.0 · keychain secrets, redaction, the file check, hooks and tracing {#v0-7-0}

### secrets.rs · the keychain, names only on disk
- refers-to: core/src/secrets.rs :: set, remove, env_for, remember_all, list, name_problem, store_error · core/src/child.rs :: AppServer::start (env) · core/src/settings.rs :: Settings.secrets
- kind: decision
- logged: v0.7.0 · 2026-10-25

The keyring crate 3 with the native stores (macOS Keychain, Windows Credential Manager, Linux Secret Service over D-Bus, crypto-rust). Not `vendored`: that would build libdbus (AFL-2.1 OR GPL-2.0-or-later) into the binary; linking the system's libdbus keeps it out of what formMCP ships, at the cost of `libdbus-1-dev` to build on Linux (WebKitGTK's packages already bring it; the installer and CI say so). The value is read from the keychain at each app start and set only on that child's environment; a listed secret that is missing, or a keychain that cannot be reached, refuses the start with the reason rather than starting the app without it. Names that change how programs run are refused (PATH, HOME, LD_*, DYLD_*, FORMMCP_* and others). The CLI reads the value from stdin so it never appears in a process list or shell history. Checked with GNOME Keyring under `dbus-run-session`: set, list, remove, the value reaching the stub app, absent from settings.json and the log; without a D-Bus session, set and the app start refuse with the Secret Service reason.

### redact.rs · what agents and the log see
- refers-to: core/src/redact.rs :: remember, text, value, SHAPES, MARK · core/src/log.rs :: record · core/src/mcp.rs :: answer (tools/call), reload_settings · core/src/http.rs :: token remembered
- kind: decision
- logged: v0.7.0 · 2026-10-25

Known values (each keychain secret of 8 characters or more, and the HTTP token) are replaced first, longest first, then token shapes: private key blocks, form.md `fmd_`, Anthropic `sk-ant-`, OpenAI `sk-`, GitHub `ghp_` and `github_pat_`, Slack `xox?-`, AWS `AKIA`, Google `AIza`, JWTs, and a keyword (bearer, token, api key, secret, password) followed by 20 or more token characters, which keeps the keyword. A bare 64-hex string is not a shape: it would hide every SHA-256 an app reports. `data` and `blob` fields (base64 media) are skipped, as are strings over 8 MB. The first build used regex without default features, which dropped the `(?i)` pattern silently (no unicode-case); regex now has its defaults. Results are cleaned unless `redact_off`; the log always.

### verify.rs · the first start is the reference
- refers-to: core/src/verify.rs :: check, trust, baselines, walk, differences, inside · core/src/mcp.rs :: start_app_server
- kind: decision
- logged: v0.7.0 · 2026-10-25

The plan said "against FormPortal's recorded digest". FormPortal 0.45.1 records only the SHA-256 of the downloaded archive (`InstalledVersion.sha256`), not the unpacked files, so there is nothing per file to compare with. formMCP records every file's digest the first time it starts a version and compares on each later start; a new version, FormPortal digest or path is recorded afresh. That catches a change after the first start, not a change before it: a FormPortal per-file manifest would close that, and is a note for FormPortal. A record whose folder is not inside FormPortal's `apps/<id>` is refused. Every start hashes the whole install (the log carries `verify_ms`); checkouts are not checked. Checked: a changed and an added file refused with both named, `verify --trust`, verify off, a record pointing elsewhere refused, a new FormPortal digest recorded afresh.

### hooks.rs · fail closed before, best effort after
- refers-to: core/src/hooks.rs :: before, after, split, shorten, run, timeout · core/src/mcp.rs :: call_app · core/src/settings.rs :: Hooks
- kind: decision
- logged: v0.7.0 · 2026-10-25

A hook is a command line split without a shell (quotes and backslashes only), so nothing is expanded. Before: JSON on stdin; nothing printed or `{"decision":"allow"}` with exit 0 allows; `deny` or exit 2 refuses with the reason; anything else refuses, so a broken policy never lets calls through. Stdout and stderr are read on two threads (64 KB each, the rest drained) so a chatty hook cannot stall on a full pipe. After: run on its own thread; only failures are logged. Hooks see arguments and results with secrets hidden and strings over 64 KB shortened. Checked with a Python policy (allow by silence, deny by answer, allow by answer), exit 2 with a stderr reason, a missing program, `sleep 5` with a 1 s limit, an unclosed quote refused when saving, and an after hook given the cleaned results.

### telemetry.rs · OTLP JSON over HTTP, no SDK
- refers-to: core/src/telemetry.rs :: export, flush, endpoint_problem, Span · core/src/mcp.rs :: answer, start_app_server, serve
- kind: decision
- logged: v0.7.0 · 2026-10-25

No OpenTelemetry SDK: a span and two delta metrics per call or app start, posted as OTLP JSON (hex trace and span ids, as the JSON encoding requires) with ureq, which formMCP already has. Attributes are names and outcomes only. A failed send is logged once per process. The first check lost the metrics: the stdio server exited before the second post, so `serve` now waits up to 5 s for sends in flight. Checked with a local collector: three spans and three metric posts for an app start, a call and a refused call, the headers from `OTEL_EXPORTER_OTLP_HEADERS` sent, and every body parsed by the opentelemetry-proto definitions.

## v0.6.0 · profiles and start policies {#v0-6-0}

### settings.rs · profiles only narrow
- refers-to: core/src/settings.rs :: Profile, ProfileFile, Settings.profiles, Settings.use_profile, Settings.start, is_off, profile_of, profile_hides_app, hides_tool, start_of, set_start, profile_from, set_profile_for, delete_profile, read_profile, write_profile, export_profile, downloads_dir, profile_name_ok, START_POLICIES, PROFILE_FORMAT
- kind: decision
- logged: v0.6.0 · 2026-10-25

A profile is apps off, tools off and start policies under a name; `use_profile` maps an agent to one. Resolution is a union: what the agent's own switches turn off, plus what its profile turns off, so a profile someone else wrote can never widen what an agent reaches (the safe reading for a shared file). Start policies from the profile take the place of the app's own. Saving copies the agent's own switches, every tool switch and every start policy. The file format (`formmcp-profile`, version 1, the profile's fields flattened beside its name) is checked on import: other formats and versions refused, the name limited to 1 to 40 letters, digits, spaces, hyphens and underscores (it becomes a file name on export), unknown app ids and policies dropped and named back, 256 KB at most. Export never overwrites: it picks `(2)`, `(3)` and so on.

### mcp.rs · start policies
- refers-to: core/src/mcp.rs :: Gateway.pending, Gateway.last_used, server, start_early, sweep_idle, idle_limit, start_app_server, running_apps, app
- kind: decision
- logged: v0.6.0 · 2026-10-25

`demand` (the default) stops an app after `FORMMCP_IDLE_MINUTES` (10) without use, which frees memory in long sessions. There is no timer: the sweep runs at the start of every request, so an idle app stops at the next request rather than at the minute; a session that goes quiet keeps its apps until it ends, as before. `session` starts an app on a background thread at initialize, so initialize answers at once and the first call finds the app ready (`server()` waits on the thread's result when the app is asked for sooner); `start_early` returns before reading the catalogue when no app has that policy, so sessions without it are unchanged. `keep` is never swept. Over HTTP the gateway is shared, so the sweep uses the policy as the current session's agent sees it. Every start is logged with its policy, every idle stop as `app-stop`; an exposed app that stops raises the tools-changed notice. App starting moved into `start_app_server`, shared by both paths.

Checked over stdio with the scratch formvis server: `session` started formvis before any call (the first `app_tools` took 1 ms); `demand` with `FORMMCP_IDLE_MINUTES=0` stopped it at the next request and started it again when asked; `keep` with the same setting did not; an unknown policy is refused. Profiles: one saved from Codex's settings (formvis off, a tool off, formvis kept) and used for Claude Code turned formvis off for Claude Code only, refused with the profile's name; a tools-only profile used for Cursor hid one tool for Cursor only; export and import round-trip; an import with an unknown app and an unknown policy dropped both and said so; another format and a name with a path refused; deleting a profile in use releases the agent; a second export to the same folder got ` (2)`.

## v0.5.0 · HTTP, apps per agent, tool switches, resources and prompts {#v0-5-0}

### http.rs · Streamable HTTP, hand-rolled, loopback only
- refers-to: core/src/http.rs :: start, Server, handle, read_request, write_reply, local_host, same, param, session_id, refuse, address · core/src/settings.rs :: token, rotate_token, token_path, write_private, HTTP_PORT, port · core/src/mcp.rs :: supported, set_session_client, transport
- kind: decision
- logged: v0.5.0 · 2026-10-25

The rules come from the MCP specification's transports page (2025-06-18, read 2026-10-25): one endpoint for POST and GET, Origin validated, localhost binding, authentication; 202 for notifications and responses; JSON or a stream for requests; 405 for GET when there is no server stream; `Mcp-Session-Id` set on the initialize response, 400 without it and 404 for an ended one, DELETE to end; 400 for an unsupported `MCP-Protocol-Version`. formMCP answers every request with one JSON body and offers no stream, so the `listChanged` capability is false over HTTP (it stays as before on stdio). Batches (2025-03-26) are still accepted. No HTTP crate: requests are small JSON-RPC posts on loopback, so a std `TcpListener` with Content-Length and chunked bodies (8 MB cap, 64 KB of headers, 30 s read timeout), one request per connection and `Connection: close` is enough, and adds nothing to NOTICE. The accept loop is non-blocking with a stop flag, so the window can stop it; dropping the server stops it, and the shared `Gateway` (and every app server it started) ends with it.

Checks, in order: the path is `/mcp`; the `Host` is 127.0.0.1, localhost or [::1] at this port; an `Origin`, when sent, is one of those at any port (the window's own dev page is a local origin; the token still applies); the bearer token, compared in constant time, read from the file on every request so New token works at once; the protocol version. Refusals of Host, Origin and token are logged (`http-refused`, reason and status, never the token). The token is 32 bytes from `getrandom` as hex, written beside and renamed with mode 0600 on Unix. Session ids are 16 random bytes; at most 64 sessions are kept, oldest dropped. Calls take the gateway's lock, so they run one at a time, as stdio does.

Checked with curl: 401 without or with a wrong token, 403 for a foreign Origin and a foreign Host, 404 for another path, 405 for GET, 400 for a bad version, 400 and 404 for a missing and an unknown session, -32700 for bad JSON, 202 for `notifications/initialized`, a batch and a chunked body answered, the old token refused (401) and the new one accepted right after `http rotate`, DELETE then 404. `/proc/net/tcp` shows the listener on 127.0.0.1 only, and the machine's own address is refused. The real Claude Code (2.1.310), added with `claude mcp add --transport http ... --header "Authorization: Bearer ..."` in a scratch home, reported Connected and was logged as `claude-code`, counted as claude, over HTTP.

### settings.rs, mcp.rs · apps off per agent, tools off per app
- refers-to: core/src/settings.rs :: Settings.off, Settings.hidden_tools, Settings.http_port, CLIENT_KEYS, client_key, client_label, is_off, set_app_for, tool_hidden, set_tool · core/src/mcp.rs :: Gateway.client, force_client, reload_settings, is_off, app, exposed_tools, family_apps, suggest_app, app_tools, call_app, start_app
- kind: decision
- logged: v0.5.0 · 2026-10-25

Settings keep what is off, not what is on, so a new Form app is offered to every agent until someone turns it off. The agent a session counts as comes from `--client` (stdio), `?client=` (HTTP), or the client's own `clientInfo.name` matched on claude, codex or cursor (Claude Code sends `claude-code`), else other; `agents install` was not changed to write `--client`, because the name already decides it and existing entries keep working. Settings are read again at every request (a small file), so a switch in the window reaches running servers at once; the cost is one read per request. `suggest_app` asks for five and drops off apps before cutting to the limit, so turning an app off does not shrink the answer. A tool off is off for every agent: per-agent tool lists would multiply the switches for little gain.

### mcp.rs, child.rs · resources and prompts on demand
- refers-to: core/src/mcp.rs :: app_resources, read_app_resource, app_prompts, get_app_prompt, tools, INSTRUCTIONS · core/src/child.rs :: capabilities, list_all, offers
- kind: decision
- logged: v0.5.0 · 2026-10-25

Like tools, an app's resources and prompts never enter formMCP's own lists; four tools fetch them for one app when asked. A child is asked only for what its initialize result declares (`offers`), so an app without resources answers with an empty list and a note instead of an error; FormPortal declares neither and answers so. `read_app_resource` returns the contents as embedded resource blocks in a tool result, which every client can show; `get_app_prompt` returns the messages as data for the agent to follow (formMCP cannot inject them as a client prompt for another server). Checked over stdio with a scratch server standing in for formvis (two resources, a template, one prompt with an argument) and with FormPortal's real server.

### toolcache.rs · tool names for the window
- refers-to: core/src/toolcache.rs :: remember, known, ToolLine, Known
- kind: decision
- logged: v0.5.0 · 2026-10-25

The window cannot list an app's tools without starting it, and every client starts its own formMCP, so each start (and each refresh in `app_tools`) writes the tool names, a shortened description and the read-only hint to `tools/<id>.json` in formMCP's folder. The window's Tools panel reads it; Load tools starts the app once in the shell to fill it.

## v0.4.2 · formMCP in the registry, never in its own list {#v0-4-2}

### setup/family.py, catalog.rs · formMCP leaves itself out
- refers-to: setup/family.py :: SELF, build · core/src/catalog.rs :: SELF_ID, merge
- kind: decision
- logged: v0.4.2 · 2026-10-24

formcompiler 0.4.1 registers formMCP (`apps/formMCP.json`, `formmcp`, with an MCP server). Listed in its own family, formMCP would offer `app_tools formmcp`, which starts another formMCP inside this one, and `suggest_app` could suggest it to an agent already using it. The generator skips the entry whose `app` is `formMCP`, and the catalogue merge skips the product `formmcp`, so neither the built-in list nor a released catalogue puts it back. Regenerated from formcompiler 0.4.1 (7c92f91): 22 apps, formskills new among them; `family_apps` is 4,421 bytes; a task about reading and downloading the Form apps' skills suggests formskills first.

## v0.4.1 · skills out of formMCP {#v0-4-1}

### family.rs, catalog.rs, mcp.rs, setup/family.py · no `skills` field
- refers-to: core/src/family.rs :: App · core/src/catalog.rs :: Agents, merge · core/src/mcp.rs :: INSTRUCTIONS, family_apps · setup/family.py :: build · cli/src/main.rs :: HELP
- kind: decision
- logged: v0.4.1 · 2026-10-24

The owner: "the skills need to be formskills and not in formMCP". formMCP is tools only: the family list no longer carries whether an app ships skills, the catalogue's `agents.skills` is not read (serde ignores the field), and `family.json` was regenerated from formcompiler 0.4.0 (30943ac) without it. The server's instructions end by saying formMCP does not handle skills and that the Form apps' released skills are viewed and downloaded in formskills, so an agent asked for a skill is sent there instead of guessing. formMCP's own agent skill (`.claude/skills/formmcp-harness`) stays in the checkout: it is the source of formMCP's released skills asset, the same as every Form app's, and formskills is where it is shown.

## v0.4.0 · the activity log {#v0-4-0}

### log.rs · what the window shows, without arguments
- refers-to: core/src/log.rs :: record, tail · core/src/mcp.rs :: answer (session, call), Gateway::server (app-start)
- kind: decision
- logged: v0.4.0 · 2026-10-24

The window and the MCP server are different processes (each client starts its own server), so the server appends one JSON line per event to `log.jsonl` in formMCP's settings folder and the window reads it. Events: `session` (the client's name and version, the exposed apps), `call` (formMCP's tool name, the app and the app's tool when there is one, ok, milliseconds) and `app-start` (app, route, ok, tool count or the first line of the reason, milliseconds), each with time and process id. Tool arguments and results are never written: they can hold the person's files, text and paths. Past 1 MB the file is renamed to `log.1.jsonl` and a new one begun. `tail(from)` returns the complete lines after a byte offset and the offset to ask from next, at most the last 64 KB, starting over when the file shrank (after a rename); a partial last line is left for the next read.

### clients.rs · Claude Code: user scope only
- refers-to: core/src/clients.rs :: state (Client::Claude)
- kind: fix
- logged: v0.4.0 · 2026-10-24

`claude mcp get formmcp` also finds a project's `.mcp.json` (this repository has one), so a window started inside the checkout reported Claude Code "Connected" with nothing at user scope. The check now runs in the home folder and counts an entry only when its output says `Scope: User`; a project entry is left out of the state and never touched. Checked with the real `claude` command against a scratch home: not connected, install (connected, user scope), remove (not connected). FormPortal's `client_state` has the same blind spot (logged in the family plan's notes for its next release).

## v0.3.0 · catalogue, suggestions, exposure, clients {#v0-3-0}

### catalog.rs · FormPortal's trust model, unchanged
- refers-to: core/src/catalog.rs :: load, read_source, verify, keys, merge · core/catalog_keys.txt
- kind: decision
- logged: v0.3.0 · 2026-10-24

formMCP trusts a catalogue exactly as FormPortal does (`core/src/signature.rs` and `portal.rs` there): an Ed25519 signature over the body, checked against keys compiled in from `core/catalog_keys.txt` plus `FORMAI_CATALOG_PUBKEY`, the same file contract and variable name, so one key pair from formcompiler's `catalog.py keygen` serves both. Neither file holds a key yet, so today every catalogue is refused with "this build trusts no catalogue key yet" and the bundled list is used; that is the intended state until the owner generates the pair. Order: the catalogue at `FORMMCP_CATALOG` (default formcompiler's `catalog` release; https, loopback http or a file) with `<url>.sig`; when that cannot be fetched, FormPortal's kept copy (`<FormPortal>/catalog/apps.json` and `.sig`), checked the same way; `FORMMCP_OFFLINE=1` reads only the kept copy; `FORMMCP_ALLOW_UNSIGNED=1` admits an unsigned one, as FormPortal's `--allow-unsigned` does. Fetches time out after 8 s. A product in the catalogue replaces the bundled entry's name, kind, summary, state, MCP and skills flags and adds its newest version; a product the bundled list lacks is added; bundled apps the catalogue lacks (not released yet) stay. Every outcome is named in `source`, so the agent and the person see which list they got and why. The catalogue is read once per session, on the first tool call, not at `initialize`, so a slow network never delays the client's start. Checked: signed (accepted, versions shown), no trusted key, tampered body, unsigned, unsigned with the override, FormPortal's kept copy offline; the default URL here fails TLS because this sandbox's proxy has its own certificate authority, and falls back as designed.

### suggest.rs · words, not a model
- refers-to: core/src/suggest.rs :: suggest, score, next_step, KIND_WORDS, STOP
- kind: decision
- logged: v0.3.0 · 2026-10-24

The task's words (lowercased, stop words dropped) are scored against each app: its id or name 5, its kind 2, any word of its name, kind, summary or the kind's word list 1 (a word matches when equal, or when both have at least four letters and share the first five). FormPortal is suggested only when the task is about installing or updating. Ties go to released apps. The word lists are formMCP's own heuristics, not a copy of any app's data. Each suggestion carries the next step: `app_tools` when reachable; no MCP server yet; installed but no launcher; not released; install with FormPortal; or install FormPortal first (its repository page). The agent still decides; when nothing matches it is told to use `family_apps`. Checked on 17 tasks (background removal, raw photos, interview video, podcast, logo, pitch deck, PDF signing, notes wiki, budget, 3D, landing page and others); a filler-word false match (FormCel and FormDAM on "out" and "own") and a kind-word overweight (FormLit above FormVis for background removal) were fixed by the stop list, the kind weight 3 to 2 and two image words.

### mcp.rs · always expose
- refers-to: core/src/mcp.rs :: Gateway::exposed_tools, call (EXPOSED_SEPARATOR) · core/src/settings.rs
- kind: decision
- logged: v0.3.0 · 2026-10-24

For an app listed in `settings.json` `expose` (or `FORMMCP_EXPOSE`), `tools/list` starts it and adds its tools as `<id>__<tool>`, described with `[<Name>]` in front, and a call to such a name goes through `call_app`. Off by default, per the plan's token rule; it is for people who live in one app. `capabilities.tools.listChanged` is true only when something is exposed; when an exposed app says its tools changed during a call, formMCP sends `notifications/tools/list_changed` after its answer. An exposed app that cannot start is skipped with a line on stderr, so formMCP still starts. Settings live in `FORMMCP_HOME`, else Application Support (`ai.nodemode.formmcp`) on macOS, `%APPDATA%\formMCP` on Windows, `~/.config/formmcp` elsewhere.

### clients.rs · FormPortal's client writer, for formMCP
- refers-to: core/src/clients.rs :: state, connect, write, remove, Launcher
- kind: decision
- logged: v0.3.0 · 2026-10-24

Ported from FormPortal's `core/src/agents.rs` (same owner and licence) with formMCP's name: Claude Code through `claude mcp add --scope user formmcp`, Codex as `[mcp_servers.formmcp]` in `$CODEX_HOME/config.toml` (section replaced or appended; a `[mcp_servers.formmcp.env]` subtable under it counts as part of the section and is replaced with it, not left behind; FormPortal's version stops at the subtable), Cursor as `mcpServers.formmcp` in `~/.cursor/mcp.json`; each file copied to `.bak-<time>` before a write; an entry that does not mention formmcp is reported `taken` and never touched. The program written is `FORMMCP_LAUNCHER` (the `./formmcp` script sets its own path) or the running executable, with `mcp`; formMCP's own settings that are set (`FORMMCP_DEV_ROOTS`, `FORMPORTAL_ROOT`, `FORMPORTAL_BIN`, `FORMMCP_CATALOG`, `FORMAI_CATALOG_PUBKEY`) go into the entry's env, because clients do not start servers with the person's shell. Codex gets `startup_timeout_sec = 600` and `tool_timeout_sec = 900` to match the child timeouts. Checked in a scratch home with existing entries: install, a second install (one section, a backup), remove (the other entries intact), a foreign `formmcp` entry left alone, an unknown client refused; Claude Code was kept off PATH so this machine's real configuration was never touched.

## v0.2.0 · the gateway {#v0-2-0}

### reach.rs · where an app can be started, without starting it
- refers-to: core/src/reach.rs :: Places, Route, Reach, portal_root, portal_program
- kind: decision
- logged: v0.2.0 · 2026-10-24

Two routes, tried in this order for an app whose registry entry says it has an MCP server: a dev checkout, then a FormPortal install. A checkout is `<root>/<app>` or `<root>/<id>` under any folder in `FORMMCP_DEV_ROOTS` holding the app's own launcher (`build.cli` from formcompiler's registry, now in `family.json` as `launcher`: `form-md` for form.md, `<app>.bat` on Windows); the launcher's `mcp` is the app's own stdio bridge, which already knows how to start or attach to its engine (formvis's port file, form.md's local server), so formMCP needs no per-app knowledge of ports. An install is a stable entry for the catalogue id in FormPortal's `installed.json` (FormTray's lookup of FormPortal's folder: `FORMPORTAL_ROOT`, else the per-OS folder), started as `<FormPortal program> app-mcp <id>`; the program is `FORMPORTAL_BIN`, else `formportal-cli` or `formportal` on PATH, else the macOS app bundle. Windows and Linux standard install paths of the FormPortal program are not guessed. Family plan Q9 (b), attaching to a running app through a port file, is not built: only formvis has one, set by its own packaged `mcp` mode, so a generic attach needs a family convention first; the launchers cover the case meanwhile. `installed.json` is re-read before every `family_apps` and every start, so an install made while the client runs is seen.

### child.rs · one app's server as a child process
- refers-to: core/src/child.rs :: AppServer::start, request, load_tools, Drop
- kind: decision
- logged: v0.2.0 · 2026-10-24

The app's server is spawned with stdin, stdout and stderr piped and formMCP's own environment, so anything the app needs (form.md's `FORMMD_MCP_TOKEN`) is set once in the client's config for formmcp. A reader thread turns stdout lines into JSON and a second keeps the last 20 stderr lines, which every failure message carries. `start` sends `initialize` (2025-06-18, client formmcp), `notifications/initialized`, then `tools/list` following `nextCursor`. `request` waits for its own id with a deadline (start 600 s, since a first run may build the app; calls 900 s; `FORMMCP_START_TIMEOUT`, `FORMMCP_CALL_TIMEOUT`), notes `notifications/tools/list_changed`, and answers any request the app sends (sampling, roots, elicitation) with -32601 so the app never waits on formMCP. Dropping the server kills and reaps the process, so closing the client ends every child.

### mcp.rs · Gateway, app_tools and call_app
- refers-to: core/src/mcp.rs :: Gateway, family_apps, app_tools, call_app, Outcome
- kind: decision
- logged: v0.2.0 · 2026-10-24

The plan's token rule decides the shape: formMCP's own tool list stays three tools whatever is installed, and an app's tools are fetched only when `app_tools` is called for it. `call_app` returns the app's `tools/call` result unchanged (`Outcome::Passed`), so its content, `structuredContent` and `isError` reach the agent exactly as the app wrote them; formMCP's own errors (unknown app, no server, not reachable, start failure with the app's stderr) are tool errors with the reason. A server that has exited is dropped and started again on the next call. When an app said its tools changed, the next `app_tools` re-reads them; formMCP's own list does not change, so it does not send `list_changed` itself. `family_apps` adds `installed` and `reach` (`dev`, `formportal`, or null; the route a running server was started by). Checked by hand: FormPortal's checkout through the dev route (33 tools, `status` passed through, its own unknown-tool error passed through), a stand-in install through `formportal app-mcp` (refused with FormPortal's reason without a launcher, listed with one), form.md's checkout (its own refusals relayed: no local server, then no token), an app with no server, an unreachable install.

## v0.1.0 · the family list and the MCP server {#v0-1-0}

### family.rs · the list is compiled in
- refers-to: core/src/family.rs :: BUNDLED, Family::bundled, Family::get, describe_source
- kind: decision
- logged: v0.1.0 · 2026-10-24

`core/data/family.json` is read with `include_str!`, so the engine, the command line and the installed app all carry the same list and none of them reads a file at run time. `bundled` checks the `format` and returns an error rather than panicking, so a bad regeneration shows up as a message from `formmcp mcp`, not a crash. `get` matches the catalogue id, the registry's app name or the display name, case-insensitively (`formvis`, `FormVis`, `formai` and `formportal` all work). The signed catalogue (`apps.json`) becomes the first source in a later version, with this file as the offline fallback.

### setup/family.py · generated from formcompiler's registry
- refers-to: setup/family.py :: build, main
- kind: decision
- logged: v0.1.0 · 2026-10-24

The family plan forbids hand-kept copies. The generator reads formcompiler's `apps/*.json`: the catalogue id, name, kind and summary, the repository, `state`, `enabled` (written as `released`) and the `agents` block (formcompiler 0.4.0). It records formcompiler's VERSION and commit. Output is sorted by id with a trailing newline, so regenerating from the same commit changes nothing; `--check` exits 1 while the file drifts. formMCP, formskills and formranker are not in formcompiler's registry yet (family plan, Phase 5), so they are not in the list.

### mcp.rs · one tool, stdio, no dependency
- refers-to: core/src/mcp.rs :: tools, family_apps, answer, serve
- kind: decision
- logged: v0.1.0 · 2026-10-24

The server is hand-rolled on `serde_json` in FormPortal's pattern (`cli/src/mcp.rs` there), so formMCP adds no MCP crate: newline-delimited JSON-RPC on stdin and stdout, batches answered as arrays, notifications (no `id`) answered with nothing, a parse error answered with -32700, an unknown method with -32601. It negotiates the protocol version the client asks for when it is one of the four FormPortal supports. `family_apps` returns the short fields only (no repository, no `released`), about 3.8 KB for 21 apps, both as text and as `structuredContent`. The instructions say formMCP never installs and that FormPortal does, which is the plan's rule that formMCP suggests and FormPortal installs. Checked by hand through `formmcp-cli mcp` and the shell's `formmcp mcp`: initialize, tools/list, family_apps with and without `mcp_only`, an unknown tool, a line that is not JSON.

### cli/src/main.rs · the same engine, no window
- refers-to: cli/src/main.rs :: main, HELP
- kind: rationale
- logged: v0.1.0 · 2026-10-24

`mcp` is checked before the list is loaded so the server reports its own errors on stderr; `version` and `help` need no list. `apps` adds `--mcp-only`; `app <id>` prints one app or exits 1 with the reason.
