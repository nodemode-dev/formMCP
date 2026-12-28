# Development Workflow

How changes are made to FormMCP: the rules in `CLAUDE.md`, the checks CI runs, and how a change gets to main. The branch model is in `.docs/BRANCHING.md`; releases are on [[Releasing]]. `AGENTS.md` and `CONTRIBUTING.md` are the short versions.

## Conventions

| Rule | What it means |
| --- | --- |
| Surgical edits | one region per change, made by hand; no sed, scripts, patches or bundles |
| HASHOUT logs | read the in-tree logs (`core/`, `frontend/`, `src-tauri/`, `android/`, `demo/`) before editing; the reason for a change goes into the log beside it. `BUILD_NOTES.md` records what each version built and checked, with US Eastern times |
| No comments in code | the reasons live in the logs |
| Zero flash | the body stays hidden until `main.ts` has built every node; filtering toggles `hidden`; nothing re-renders |
| Tokens | every `z-index` from `frontend/src/styles/layers.css`, every colour, space and radius from `tokens.css` |
| Generated lists | `core/data/family.json` comes only from `setup/family.py`; never edit it by hand |
| Scope | FormMCP suggests, FormPortal installs: never add a tool that installs, updates or removes an app. Form family only, no third-party or remote MCP servers |
| Secrets | in the system keychain, or sealed in `secrets-private.json` where there is none, both through `core/src/keybox.rs`; never in plain text in a file, the log, an error, a hook's input or a span |
| HTTP | 127.0.0.1 only, token, Host and Origin checked on every request |
| No emoji, no em dash in Markdown | anywhere |
| Versions | `vX.Y.Z` with dots |
| Commits | nodemode-ai's own work as `nodemode-ai <mackin@nodemode.ai>`; a contributor, and any chat or agent working for one, under the contributor's own name and GitHub email; nobody else's commits are re-authored, re-signed, squashed or rebased; no `Co-Authored-By:`, `Claude-Session:` or other attribution line; no "Generated with" in pull requests |
| Licences | every new dependency, binary, font or data file gets a `NOTICE.md` row first; `setup/notices.py --check` must pass |
| Tests | live in the crates' tests folders (`core/tests/`, `cli/tests/`); write only the tests the family test plan names |

## What CI checks

`.github/workflows/ci.yml` runs on pushes to main and `compile_v*`, on pull requests, and by hand. Runs on main and `compile_v*` are never cancelled, because formcompiler releases a commit only when this workflow passed on it.

| Job | Steps |
| --- | --- |
| frontend | `npm ci`, `npm audit`, `npm run typecheck`, `npm run build` |
| rust | `libdbus-1-dev` and `pkg-config`, `cargo check --locked -p formmcp-core -p formmcp-cli` |
| test | `python3 -I setup/notices.py --check`, then `cargo test --locked -p formmcp-core -p formmcp-cli` (the family list and its generator, catalogue keys, reach, MCP over stdio and HTTP, family layers, notices) |
| scripts | shell syntax, the Python setup scripts compile, `setup/family.py --family setup/family.spec.json --check`, no em dash in tracked Markdown and no emoji in tracked text |

`.github/workflows/wiki.yml` publishes `.docs/wiki` when it changes on main.

## A change, start to finish

1. Branch from main: `feat/<topic>`, `fix/<topic>`, `docs/<topic>` or `chore/<topic>`.
2. Make the change by hand; add the HASHOUT log entry.
3. Run what CI runs: in `frontend/`, `npm run typecheck` and `npm run build`; at the root, `cargo test --locked -p formmcp-core -p formmcp-cli` and `python3 -I setup/notices.py --check`.
4. Commit under the identity the Commits row above gives. The owner signs and pushes the owner's own work with `fpush` (or `formpr`), which opens the pull request; a contributor opens one from a fork.
5. The pull request merges into main with a merge commit when CI passes. Never squash, never rebase-merge.

## Related

[[Releasing]] · [[Getting-Started]] · [[Troubleshooting]]
