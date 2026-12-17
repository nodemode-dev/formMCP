# Branching

- `main` is always releasable. Work lands on `main` in small commits by `nodemode-ai <mackin@nodemode.ai>`, with no attribution trailers.
- Work branches are short-lived and named by intent: `feat/<topic>`, `fix/<topic>`, `docs/<topic>`, `chore/<topic>`, each from `main` and back to `main` through a pull request.
- Pull requests merge into `main` with a merge commit, through the owner's `fpush` (or `formpr`), once `ci.yml` passes. Never squash and never rebase-merge.
- A release is a branch `compile_vX.Y.Z` that the owner's `formai-build` creates or moves to `main`'s head after the version bump commit; nobody pushes one by hand. CI runs on it, and formcompiler (nodemode-dev/formcompiler) builds it with `./build_app` and drafts the release `formMCP-vX.Y.Z` from it (its registry entry for FormMCP). This repository's CI builds nothing itself.
- Tags read `v` and three numbers with dots (`v0.17.1`) and belong to `main` only; formcompiler sets them for the gated commit.
- Versions are `vX.Y.Z` with dots: patch for fixes, minor for a feature, major for a breaking change. The version lives in `Cargo.toml` (workspace), `Cargo.lock` (the three crates), `src-tauri/tauri.conf.json`, `frontend/package.json` and its lock, the README badges, `android/README.md`'s build line, the HASHOUT logs' current build lines, `BUILD_NOTES.md` and `CHANGELOG.md`, all in the last commit of the release series, `chore(release): X.Y.Z`.
- The wiki is edited in `.docs/wiki/`, never in the GitHub wiki UI; `.github/workflows/wiki.yml` publishes it when it changes on `main`. The GitHub wiki must have one page created by hand once before the first publish.
