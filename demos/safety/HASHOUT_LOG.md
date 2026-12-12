# HASHOUT_LOG · demos/safety · formMCP

Living log for demo 3. Source files stay comment-free; what they would have said lives here.

Current build version: v0.16.1
Last updated: 2026-12-11 · v0.16.1 Grok in demo 3; v0.16.0 rebuilt for the version it shows and the window's new look (no demo changes; its recording keeps four agents); 2026-11-30 · v0.15.1 rebuilt for the version it shows (no demo changes); v0.15.0 rebuilt for the version it shows and the window's Extensions menu cap and hint (no demo changes); 2026-11-20 · v0.14.1 rebuilt for the version it shows (no demo changes); v0.14.0 four agent programs and FormVis's surfaces; v0.9.1 rebuilt for the version it shows (no demo changes); v0.9.0 rebuilt with the window's Extensions button (empty list: no extension route in a file:// demo); first release of the safety and activity demo

## v0.16.1 · Grok in demo 3 {#v0-16-1}

### engine.ts, bench.ts, scenario.ts, src/index.html · Grok, the fifth agent
- refers-to: demos/safety/src/engine.ts :: CLIENT_NAMES · demos/safety/src/bench.ts :: AGENTS · demos/safety/src/scenario.ts :: RECORDING, CLIENT_NAME, seed · demos/safety/src/index.html :: .clients, #agent
- kind: change
- logged: v0.16.1 · 2026-12-11

The window copy has a fifth client card and Grok in the Apps for picker; the bench's agent lists have it before other agents, and an imported log's `"as": "grok"` rows replay as Grok. The recording gains two calls, appended last so the two refused HTTP requests stay after calls 6 and 9: Grok asks `family_apps`, then renders the edit with FormCut's `formcut_render` (a changing tool, so the before hook judges it and FormCut's session start policy applies). Grok's session uses the stand-in name "grok", which the engine's `client_key` counts as grok. All five clients start connected, through demo 1's shim, which knows Grok since v0.16.0.

## v0.14.0 · four agent programs, FormVis's surfaces {#v0-14-0}

### engine.ts, bench.ts, scenario.ts, src/index.html · Antigravity in demo 3
- refers-to: demos/safety/src/engine.ts :: CORE_VERSION, CLIENT_NAMES · demos/safety/src/bench.ts :: AGENTS, buildHooks · demos/safety/src/scenario.ts :: RECORDING, CLIENT_NAME, seed · demos/safety/src/index.html :: .clients, #agent
- kind: change
- logged: v0.14.0 · 2026-11-20

The window copy has a fourth client card and Antigravity in the Apps for picker; the bench's agent lists have it before other agents. The recording gains a thirteenth call, Antigravity asking `suggest_app`, appended last so the two refused HTTP requests stay after calls 6 and 9; its session uses the stand-in name "antigravity" because the name the real program gives has not been seen. All four clients start connected. `CORE_VERSION`, which the hook events and the OTLP bodies carry, is the build's version instead of a fixed 0.9.1. Rebuilt with the real tokens.css, so the page takes FormVis's surfaces from 0.13.0.

## v0.8.4 · safety and activity {#v0-8-4}

### main.ts, isolate.ts, scenario.ts · the real window with a recorded session
- refers-to: demos/safety/src/main.ts :: import order · src/isolate.ts · src/scenario.ts :: patched, seed
- kind: decision
- logged: v0.8.4 · 2026-11-07

Imports run in order: the real stylesheets, this demo's css, isolate (a throwing `localStorage` getter, so nothing is shared with demo 1), scenario, the real `frontend/src/main.ts`, then the bench. scenario.ts imports demo 1's shim and wraps `invoke`: `safety` and every command that changes it also return the `checked` list (the installs' file records, changed ones first) and tell the bench through a `safety-change` event; `verify_trust` clears an install's changed files; `snapshot` marks the nine installed apps. It then sets the Safety state the demo opens with (both hooks, tracing to the simulated collector, two secret names whose values are known to the hider, one start policy) and seeds the Activity log, synchronously, before the real window starts polling: it connects the clients, clears the entries that makes, runs the twelve recorded calls through the engine at back-dated times and keeps the label each had.

### engine.ts · the pipeline as the engine orders it
- refers-to: demos/safety/src/engine.ts :: evaluate, commit, otlp, exportSpan, fileProblem
- kind: decision
- logged: v0.8.4 · 2026-11-07

`evaluate` returns a trace: eight steps with a state and a note each, the outcome label the Activity log shows, what the app sent and what the agent sees, the log lines and the span. It follows `mcp.rs`: app off, tool off, before hook, start and file check, the app runs the tool, after hook, hiding, log and span. It never mutates the log, so the Replay can run it freely on every change; `commit` writes its lines (through the same redaction) and spans. Refusal wording is the engine's, including the profile name when a profile turned an app off.

### hooks.ts · named scripts, not a shell
- refers-to: demos/safety/src/hooks.ts :: split, runLine, judge, SCRIPTS
- kind: decision
- logged: v0.8.4 · 2026-11-07

`split` and `judge` are ports of the engine's command splitting and decision rules. A browser cannot run a command, so six named scripts (guard.py, read-only.py, no-deletes.sh, chatty.sh, slow.sh, audit.py) are modelled in TypeScript beside their source text, `echo`, `true` and `false` are understood, an interpreter given an unknown file fails the way a missing file does, and an unknown program fails to start. The page says so.

### bench.ts · six tabs, built once
- refers-to: demos/safety/src/bench.ts :: build, buildReplay, buildTry, buildHooks, buildTracing, buildFiles, buildAsking
- kind: decision
- logged: v0.8.4 · 2026-11-07

The window's own controls stay the source of truth: the bench changes settings by clicking the real switches and submitting the real hook and tracing forms, so the Safety panel, its note line and the Activity log react as in the app. Panes are built once; a repaint changes text and `data-` attributes in place. The Replay list, the step rows and the Files rows have fixed slots; the tool select in Try a call, the span list and a loaded log are rebuilt only on the person's own action. `booting` stays until the Safety panel has opened and read its state (and the icons decoded, 1.5 s failsafe), so the first frame is final. The Safety panel and the bench sit above the app list through CSS `order`; the markup stays the window's.

### Not done
- No real consent prompt exists in formMCP, so none is simulated (see the last tab).
- Hook scripts are modelled, not run.
- Checked in Chromium over file:// only.
