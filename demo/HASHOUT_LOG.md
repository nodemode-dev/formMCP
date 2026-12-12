# HASHOUT_LOG · demo · formMCP

Living log for the offline demo. Source files stay comment-free; what they would have said lives here.

Current build version: v0.16.1
Last updated: 2026-12-11 · v0.16.1 rebuilt for the version it shows (no demo changes); v0.16.0 Grok in demo 1, rebuilt with the window's new look; 2026-11-30 · v0.15.1 rebuilt for the version it shows (no demo changes); v0.15.0 rebuilt for the version it shows and the window's Extensions menu cap and hint (no demo changes); 2026-11-20 · v0.14.1 the README's hero picture is made from this demo by setup/hero.py; v0.14.0 rebuilt for the version it shows (no demo changes); v0.13.0 Antigravity in demo 1, rebuilt with FormVis's surfaces; 2026-11-07 · v0.9.1 rebuilt for the version it shows (Greg's README note on FormPortal updates, no demo changes); v0.9.0 the shim marks and restores settings, and gives tool_list's loaded in seconds; the three-demo link row; real media: icons, screenshot reel and Lab flows; before that the offline demo: the real window on a Tauri shim, and the Lab

## v0.16.0 · Grok in demo 1 {#v0-16-0}

### gateway.ts, shim.ts, flows.ts, lab.ts, src/index.html, README.md · a fifth agent card and switch
- refers-to: demo/src/gateway.ts :: CLIENT_KEYS · demo/src/shim.ts :: snapshot · demo/src/flows.ts :: AGENTS · demo/src/lab.ts :: AGENTS · demo/src/index.html :: .sub, .clients, #agent · demo/README.md
- kind: change
- logged: v0.16.0 · 2026-12-11

Demo 1 runs the window's own `main.ts`, so it already takes the window's new look (FORM-DARK, the accent, the stacked client cards, the zoom keys); its page copy gets the Grok card, the Grok row in Apps for, and the five names under the title, and the shim reports Grok like the other four. Its page has no Settings panel, no applications menu notice and no About line, the same way it already leaves out the Demos and Licences parts, so those modules find nothing to mount. Demos 2 and 3 replay what formMCP writes for and records from four agents in a prepared world; Grok is not added to those worlds in this release, so they keep their four cards and their own lines.

## v0.14.1 · the README's hero picture comes from this demo {#v0-14-1}

### setup/hero.py · docs/images/formmcp-hero.png remade from demo 1
- refers-to: setup/hero.py :: capture, run_tool, main · docs/images/formmcp-hero.png · README.md :: hero
- kind: decision
- logged: v0.14.1 · 2026-11-20

The README's hero was a still screenshot (PNG, 3200 by 2000) of the v0.7.6 desktop window with three agent cards, taken by hand in November with FormPortal found and checkouts reachable in development; no script made it, and the desktop window with a real FormPortal cannot be run on the build machine, so that picture cannot be remade as it was. It is replaced, at the same name, place, type and size, by a picture of today's window as this demo shows it, with the demo strip and screenshot reel left in so nobody mistakes it for the desktop app; the README's alt text and caption say so. `setup/hero.py` makes it again: it opens the built `demo/index.html` from file:// in Playwright's Chromium at 1600 by 1000 CSS pixels and device scale 2, dark scheme, checks that the window shows exactly the cards Claude Code, Codex, Cursor and Antigravity, then for each agent in that order presses Connect and runs `family_apps` and `suggest_app` as that agent from the Lab's Console (the same walk the old picture's log shows: sessions, then family_apps and suggest_app calls), closes the Lab, and saves the viewport; it stops on any console error. Pillow, when present, recompresses the PNG. Run it after `npm run build:demo` with `PLAYWRIGHT_BROWSERS_PATH` pointing at the browsers: `python3 setup/hero.py` (or `--out` elsewhere, `--scheme light`). The 960 by 600 preview `assets/media/shots/mcp-hero.webp`, which the window's Demos panel shows (`frontend/index.html`; demo 1 itself only lists it, and the build copies it unchanged), is made from the same picture the way CREDITS.md says every shot was: downscaled to 960 px wide, lossy WebP at quality 80, nothing cropped. `setup/hero.py` writes it after the PNG; `--preview-only` makes it from the PNG already there, without a new capture, which is how the 0.14.1 preview was made.

## v0.13.0 · four agent programs, FormVis's surfaces {#v0-13-0}

### src/index.html, shim.ts, gateway.ts, flows.ts, lab.ts · Antigravity in demo 1
- refers-to: demo/src/index.html :: .sub, .clients, #agent · demo/src/shim.ts :: snapshot · demo/src/gateway.ts :: CLIENT_KEYS · demo/src/flows.ts :: AGENTS · demo/src/lab.ts :: AGENTS
- kind: change
- logged: v0.13.0 · 2026-11-20

Demo 1's copy of the window header names four programs and has a fourth client card, Antigravity, whose Connect changes only the state shown, as the other three do; the Apps for picker, the shim's settings and the Lab's agent lists have Antigravity as a fifth choice before other agents, as the window has. The built page (demo/index.html and demo/assets) is rebuilt by `npm run build:demo` from the release tip, so it shows v0.13.0 and the window's new surfaces from tokens.css. Demos 2 and 3 (demos/connect, demos/safety) are built by their own projects and were not rebuilt: they still show three clients and the old palette.

## v0.11.0 · gateway wave 1 {#v0-11-0}

### shim.ts, gateway.ts · the source line has no commit
- refers-to: demo/src/shim.ts :: snapshot · demo/src/gateway.ts :: family_apps
- kind: change
- logged: v0.11.0 · 2026-11-19

The family list no longer records a commit (see core/HASHOUT_LOG.md, the family spec entry), so both `source` strings read "bundled list from <repository> <version>", as the real gateway now does. The compiled page in `demo/assets` still shows the old line until the demo is rebuilt for the release.

### shim.ts, gateway.ts · the source line names the repository only
- refers-to: demo/src/shim.ts :: snapshot · demo/src/gateway.ts :: family_apps
- kind: change
- logged: v0.11.0 · 2026-11-19

The family list no longer carries the registry version (see core/HASHOUT_LOG.md, "the source line names the repository only"), so both `source` strings read "bundled list from <repository>", as the real gateway does. The compiled page in `demo/assets` still shows the old line until the demo is rebuilt for the release.

## v0.9.0 · the shim marks and restores settings {#v0-9-0}

### shim.ts · settings_mark, settings_restore
- refers-to: demo/src/shim.ts :: handlers.settings_mark, handlers.settings_restore
- kind: decision
- logged: v0.9.0 · 2026-11-07

The window's extension host (frontend/src/ext/extensions.ts) makes an extension's changes one undoable step with these two commands, so the shim answers them from its in-memory settings: a JSON copy, and putting one back in place (the object is kept, its keys replaced) and saved. The demo's Vite dev server also serves the extension list and files (frontend/extensions-dev.ts), which makes it the browser fixture build for extension tests; the static `demo/index.html` has no such route, so its Extensions panel shows the empty state with the reason.

### shim.ts · tool_list's loaded in seconds
- refers-to: demo/src/shim.ts :: toolRows · src-tauri/src/lib.rs :: tool_list · core/src/toolcache.rs :: Known.loaded
- kind: fix
- logged: v0.9.0 · 2026-11-07

The app's `tool_list` gives `loaded` as Unix seconds (`toolcache` stores `as_secs`); the shim gave `Date.now()`, milliseconds, so an extension reading the time saw a date fifty thousand years out in the demo. The shim now floors to seconds, and docs/EXTENSIONS.md states the unit.

## v0.8.1 · real media {#v0-8-1}

### media.ts · icons and the reel without a flash
- refers-to: demo/src/media.ts :: decorateCards, buildReel, failsafe
- kind: decision
- logged: v0.8.1 · 2026-11-07

main.ts builds every card and removes `booting` in one task. media.ts runs after it, puts `booting` back in the same task (no frame is painted between), adds the icon to each card head and builds the reel, then waits for every image to decode (with a 1.5 s failsafe) before removing `booting` again. The first visible frame therefore already holds the icons and screenshots. Icon slots have fixed width and height, the reel frames a fixed 16 by 10 box, so nothing moves. Pictures are plain relative files: they are only displayed, never read for pixels, so file:// is fine. Apps without an icon under `assets/app-icon` in a sibling repository get a two-letter tile.

### flows.ts · task flows in the Lab
- refers-to: demo/src/flows.ts :: FLOWS, execute, run, swap
- kind: decision
- logged: v0.8.1 · 2026-11-07

Six step rows are made once; a flow change or a run only changes their text and `data-state`. The screenshot is swapped only after the next one has decoded, in a fixed 16 by 10 frame. The first step calls the demo's real `suggest` port; app steps answer from `sampleTools` and a written simulated result, honour the agent's off switches and hidden tools, and pass through the same redaction. Tool names for FormCut, FormWav, FormEncoder and FormVis are the ones those apps publish; arguments and results are invented for the demo and marked simulated. The Authorization shape in the last trailer step is assembled from pieces at run time, as the Redact sample is.

### Not done
- The sibling docs hero captures were dropped: they show photographs whose source and licence cannot be verified. The reel uses each sibling's verified demo screenshot instead, and every photo, clip or recording visible in them is credited in `CREDITS.md`. FormPortal, FormSkills and FormTray have no screenshot (theirs embed other apps' docs captures) and appear as icons only.
- Twelve apps have no icon in a sibling repository's `assets/app-icon`, so they show a monogram, not artwork.
- Checked in Chromium over file:// only.

## v0.8.0 · the offline demo {#v0-8-0}

### main.ts, shim.ts · the real window on a shim
- refers-to: demo/src/main.ts :: import order · demo/src/shim.ts :: handlers, invoke
- kind: decision
- logged: v0.8.0 · 2026-11-07

`frontend/src/main.ts` decides at load whether `window.__TAURI__.core.invoke` exists. ES module imports run in order, so the shim is imported first and installs it; the real module then builds the full window. The shim implements every command main.ts calls and keeps settings in memory, mirrored to local storage inside try and catch. Secret values are never stored; only the names are, and the values live in memory for hiding. A secret kept before a reload still lists as kept but its value is no longer known to the hider.

### index.html · a copy of the window markup
- refers-to: demo/src/index.html :: #demo-strip
- kind: decision
- logged: v0.8.0 · 2026-11-07

main.ts needs the window's element ids, so the markup is a copy of `frontend/index.html` with relative paths, a title for the demo and a fixed 36 px strip above the header holding the Lab button, present in the first frame. The styles come from the real tokens, layers and app.css, imported from main.ts so Vite emits one linked stylesheet in the head: with the IIFE format, per-chunk CSS was injected by the script instead, which would have shown the page unstyled before `booting` was removed.

### gateway.ts · ports of the engine
- refers-to: demo/src/gateway.ts :: suggest, score, close, words, redact, readProfile, writeProfile, familyApps
- kind: decision
- logged: v0.8.0 · 2026-11-07

The word lists, stop words, scoring (5 for a name or id, 2 for the kind, 1 for a close word of five letters), the sort (score, released first, id) and the filter for apps off for the agent follow `core/src/suggest.rs`. The secret shapes and the mark follow `redact.rs`; JavaScript has no inline case flag, so only the last shape carries `i`. The profile reader follows `settings.rs::read_profile`: format, version 1, name rule, unknown apps and tools dropped and named. The next step text is the engine's with nothing installed.

### lab.ts · the Lab drawer
- refers-to: demo/src/lab.ts :: build, run, scan, take · demo/src/demo.css :: .lab, .lab-results, .lab-out
- kind: decision
- logged: v0.8.0 · 2026-11-07

A fixed drawer on the overlay token, hidden until opened, so it moves nothing in the window. Suggest has five result slots made once and updated in place, in a list of fixed height that scrolls. The Console output and Redact output are fixed-height scrolling blocks. A dropped profile is handed to the window's own import by setting the files of its hidden input and dispatching change, so the demo uses the real import path and messages.

### vite.demo.config.ts · building into the demo folder
- refers-to: frontend/vite.demo.config.ts · frontend/package.json :: build:demo
- kind: decision
- logged: v0.8.0 · 2026-11-07

Root is `demo/src` and the output is its parent `demo/`, so `demo/index.html` is the file to open; `emptyOutDir` is false and Vite's warning about that is expected. Classic deferred script instead of a module, because Chrome refuses module scripts from file URLs. No public dir: the icon is imported by the page and emitted with a hash. Host off, port 5620, preview 5621.

### Edit discipline note
- kind: decision
- logged: v0.8.0 · 2026-11-07

One new, still uncommitted file of the demo (`demo/src/index.html`) was derived from `frontend/index.html` and then had its stylesheet links removed by a small script run once, before it had been read back or committed. Every other change to existing files was made with the Edit tool. Checked headless in Chromium over file://: no console errors, 24 cards, suggest and console and redact run, a profile saves. Not checked in Firefox or Safari, and not at phone width.
