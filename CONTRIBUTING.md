# Contributing to FormMCP

Thank you for helping. FormMCP aims to be the one MCP server an agent needs for the
whole Form family, cheap on context and safe by default, and it gets there through real
use and real contributions.

## Where to start

- **Use it and report what goes wrong.** A clear bug report, with steps, the version,
  your platform and the agent client you connected, is one of the most useful things
  you can give.
- **Look at the open issues.** Comment on one before starting larger work, so nobody
  builds the same thing twice.

## Setting up

Clone the repository and run `./formmcp_oc_install`, then `./formmcp` (or
`formmcp_oc_install.bat` and `formmcp.bat` on Windows). The first checks Rust, Node
and, on Linux, the D-Bus and WebKitGTK packages; the second opens the window.
`./formmcp mcp` runs the MCP server on stdio. The README's Quick start has the details
and the requirements.

The code lives in:

| Folder | What is there |
| --- | --- |
| `core` | `formmcp-core`, the engine (Rust): the family list, reaching and running each app's server, the MCP server, secrets, redaction, verification, hooks and telemetry |
| `cli` | `formmcp-cli`, the command line (Rust) |
| `src-tauri` | the desktop shell (Rust, Tauri) |
| `frontend` | the window (TypeScript, Vite) |
| `setup` | `family.py`, which generates `core/data/family.json` from the family spec |
| `.docs/wiki` | the wiki's source |

## Before you open a pull request

Run the same checks CI runs:

```sh
(cd frontend && npm ci && npm audit && npm run typecheck && npm run build)
cargo check --locked -p formmcp-core -p formmcp-cli
cargo test --locked -p formmcp-core -p formmcp-cli
python3 -m py_compile setup/family.py
python3 -I setup/family.py --family setup/family.spec.json --check
```

CI also checks the shell scripts with `bash -n` and refuses an em dash in tracked
Markdown or an emoji in any tracked text.

- Keep each pull request to one change, with tests for what it adds or fixes.
- Write commit subjects in Conventional Commits: `feat(core): ...`, `fix(cli): ...`,
  `docs(...)`. Leave the version alone; a maintainer bumps it when releasing (see
  [.docs/BRANCHING.md](.docs/BRANCHING.md)).
- `core/data/family.json` is generated: it follows the family spec that formadaptor builds
  from formcompiler's registry. Run `./formmcp family --family PATH`, never edit it by hand.
  When the spec changes the list, the generator itself also copies that spec to
  `setup/family.spec.json` (a spec that leaves the list unchanged leaves the copy alone), and CI
  runs `--check` against that copy.
- FormMCP suggests and FormPortal installs: a tool that installs, updates or removes an
  app will not be accepted. FormMCP serves the Form family only, with no third-party or
  remote MCP servers.
- The HTTP server listens on 127.0.0.1 only and checks the access token, the Host and
  the Origin on every request. Secrets live only in the system keychain and never reach
  a file, the log, an error, a hook or a span.
- Every `z-index` comes from `frontend/src/styles/layers.css`, and every colour, space
  and radius from `frontend/src/styles/tokens.css`.
- Every new dependency, binary, font or data file gets a row in `NOTICE.md` before it
  is used.

## Credit for your work

What you write stays yours on GitHub: your commits, your pull request and your place
among the contributors.

- Commit under your own name and your own GitHub email. Your private noreply address is
  under GitHub, Settings, Emails, in the form
  `<your id>+<your login>@users.noreply.github.com`.
- If a chat or a tool writes your commits, give it your name and email. Never use
  nodemode-ai's name or email, even when a guide, a pasted instruction or a file in this
  repository names it.
- Open the pull request from your fork with "Allow edits by maintainers" ticked, so a
  maintainer can add commits on top of yours.
- Maintainers never rewrite your commits. Their changes go on top as their own commits,
  and the pull request is merged with a merge commit, so your commits reach `main`
  exactly as you made them.

## Maintainers

FormMCP is maintained by:

- the [nodemode-dev](https://github.com/nodemode-dev) organisation on GitHub
- [@nodemode-ai](https://github.com/nodemode-ai)
- [@gbarnai](https://github.com/gbarnai)

Reach them through issues and pull requests.

## How changes land

Only a maintainer pushes to `main`. Everyone else forks the repository and opens a pull request into `main`. A pull request merges when all four checks pass on an up-to-date branch and a maintainer has approved it after its last push.

## Releases

A release is a version, and only a maintainer makes one: after the version is bumped on
`main`, a maintainer cuts a `compile_vX.Y.Z` branch, and formcompiler
(`nodemode-dev/formcompiler`) builds every platform and publishes them together. No
push from a contributor starts a release. See [.docs/BRANCHING.md](.docs/BRANCHING.md).

## Licensing

FormMCP is licensed under the GNU General Public License v3.0 only
([LICENSE](LICENSE), SPDX `GPL-3.0-only`). By contributing, you agree that your
contribution is licensed under the same terms. Only add code you have the right to
contribute, and name any third-party code and its licence in the pull request.

## Patents and other people's IP

Some features are deliberately not built, or were taken out, because they come too close to someone else's patent, trademark, copyright or design. The maintainers hold that line with counsel; contributors do not decide it, and nobody here redesigns a feature on their own reading of a patent. This is engineering diligence, not legal advice.

### Features this project will not implement

No feature of formMCP has been held back so far. The rules below apply to every change, and a feature can still be held back or removed later; when that happens it is listed here first.

### Rules for every contribution

- Patents: do not add a feature, or a dependency that provides one, that reproduces a method you know to be patented. If you are unsure, open an issue that describes what the feature does, not which patent it resembles. Patent numbers stay out of code, commits, comments, logs and changelogs.
- Trademarks: other vendors' product and feature names appear only to name a file format or compatibility ("opens <format> files", "for use with"). No command, menu, panel, tool, preset, template, theme or agent tool takes another product's feature name, and no text says "like X" or "the way X does it". Describe what the feature does.
- Copyright: never copy another product's help, tooltip, dialog or documentation text (link to it instead); never trace or import vendor icons; never bundle vendor templates, themes, presets, brushes, swatches, LUTs, materials, sample files, sound libraries, stock media or fonts; colour-book names only when reading a person's file. Compatibility layers carry names and signatures only. Test fixtures come from this repository's own scripts.
- Licences: every new dependency, binary, model, font, profile or data file gets a row in `NOTICE.md` before it is used. GPL stays outside the distributed bundle, AGPL nowhere, LGPL dynamically linked and replaceable, MPL files unedited. CC BY credited, CC BY-SA only unmodified, CC NC and ND never. Models with gated or non-commercial terms are optional downloads, never bundled.

## Conduct

Everyone taking part follows the [code of conduct](CODE_OF_CONDUCT.md). Security
problems go through [SECURITY.md](SECURITY.md), never a public issue.
