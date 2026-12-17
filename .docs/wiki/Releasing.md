# Releasing

FormMCP builds nothing for release in its own repository. formcompiler (nodemode-dev/formcompiler) builds, signs and drafts every release from its registry entry for FormMCP (apps/formMCP.json there), and its publishing pipeline feeds the download store and the download index at formai.tools. This repository's job is to land a version bump on main with CI green. FormMCP has no updater: FormPortal updates it.

## The release flow

1. **The work** lands on main through pull requests, each merged with a merge commit ([[Development-Workflow]]).
2. **The release commit** is the last of a series: `chore(release): X.Y.Z`. It changes every version site (below), adds the release's section to `CHANGELOG.md` and its entry to `BUILD_NOTES.md`.
3. **The pull request.** The owner's `fpush` (or `formpr`) signs the commits, opens the pull request and merges it with a merge commit when CI passes.
4. **The build.** The owner runs `formai-build`, which creates or moves `compile_vX.Y.Z` to main's head and starts formcompiler. Nobody pushes a `compile_v*` branch by hand. CI also runs on `compile_v*`.
5. **The gate.** formcompiler checks the branch's version against `src-tauri/tauri.conf.json` and that `ci.yml` passed on that commit.
6. **The builds.** formcompiler's entry is in `commands` mode: `./build_app --no-install` on macOS (arm64 and x64) and Linux x64, `call build_app.bat` on Windows x64. The experimental Android extra runs `setup/build_android "$FORMCOMPILER_VERSION"` ([[Android]]); its failure does not block the release (v0.17.0 shipped without an APK this way).
7. **Publish.** formcompiler drafts the release `formMCP-vX.Y.Z` on its release page; the owner reviews and publishes it.

## Version sites

The v0.17.1 release commit (`git show --stat 99bf979`) changed these:

| File | What changes |
| --- | --- |
| `Cargo.toml` | the workspace version |
| `Cargo.lock` | the three crates |
| `src-tauri/tauri.conf.json` | `version` (formcompiler and the Android build read it here) |
| `frontend/package.json`, `frontend/package-lock.json` | `version` |
| `README.md` | the version badge and the `Status: Live - vX.Y.Z` badge |
| `android/README.md` | the build line's version |
| `core/HASHOUT_LOG.md`, `frontend/HASHOUT_LOG.md`, `src-tauri/HASHOUT_LOG.md`, `android/HASHOUT_LOG.md` | the current build lines |
| `BUILD_NOTES.md` | the version's entry |
| `CHANGELOG.md` | the release's section |

## The CHANGELOG

Newest first. Each section is headed `## vX.Y.Z · YYYY-MM-DD`, opens with one sentence, then Added, Changed and Fixed written for the person. A release that only carries a failed build's fix says so first (v0.17.1 carries v0.17.0). It says when the demos were or were not rebuilt.

## The family list before a release

`./formmcp family --family PATH --check` against the newest family spec says whether the built-in list has drifted. When it has, run it without `--check`, commit `core/data/family.json` and `setup/family.spec.json`, and CI checks them.

## Related

[[Development-Workflow]] · [[Desktop-Shell]] · [[Android]]
