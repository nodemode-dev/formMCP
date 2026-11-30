import glob
import json
import os
import subprocess
import tomllib
from typing import Dict, List, Optional, Tuple

ROOT_CRATES = ("formmcp", "formmcp-cli")
LICENCE_PREFIXES = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "UNLICENSE", "AUTHORS")
METADATA_TIMEOUT = 900
VENDORED = os.path.join("setup", "licence_texts")
Crate = Tuple[str, str]


def locked_crates(repo: str) -> List[Crate]:
    with open(os.path.join(repo, "Cargo.lock"), "rb") as handle:
        packages = tomllib.load(handle)["package"]
    versions: Dict[str, List[str]] = {}
    for package in packages:
        versions.setdefault(package["name"], []).append(package["version"])
    by_key = {(p["name"], p["version"]): p for p in packages}
    queue = [(p["name"], p["version"]) for p in packages if p["name"] in ROOT_CRATES and "source" not in p]
    missing = set(ROOT_CRATES) - {name for name, _version in queue}
    if missing:
        raise ValueError(f"Cargo.lock has no workspace crate {', '.join(sorted(missing))}")
    seen = set(queue)
    while queue:
        key = queue.pop()
        for spec in by_key[key].get("dependencies", []):
            dep = _dependency(spec, versions)
            if dep not in seen:
                seen.add(dep)
                queue.append(dep)
    return sorted(crate for crate in seen if "source" in by_key[crate])


def _dependency(spec: str, versions: Dict[str, List[str]]) -> Crate:
    parts = spec.split(" ")
    if len(parts) >= 2:
        return parts[0], parts[1]
    return parts[0], versions[parts[0]][0]


def cargo_metadata(repo: str, offline: bool) -> Dict[Crate, dict]:
    cargo = os.environ.get("CARGO", "cargo")
    command = [cargo, "metadata", "--format-version", "1", "--locked"] + (["--offline"] if offline else [])
    try:
        done = subprocess.run(command, cwd=repo, capture_output=True, text=True, check=True, timeout=METADATA_TIMEOUT)
    except (OSError, subprocess.SubprocessError):
        return {}
    return {(p["name"], p["version"]): p for p in json.loads(done.stdout)["packages"]}


def _registry_manifest(crate: Crate) -> Optional[str]:
    home = os.environ.get("CARGO_HOME", os.path.join(os.path.expanduser("~"), ".cargo"))
    found = glob.glob(os.path.join(home, "registry", "src", "*", f"{crate[0]}-{crate[1]}", "Cargo.toml"))
    return found[0] if found else None


def _from_manifest(path: str) -> dict:
    with open(path, "rb") as handle:
        package = tomllib.load(handle).get("package", {})
    return {"license": package.get("license"), "license_file": package.get("license-file"),
            "repository": package.get("repository"), "manifest_path": path}


def describe(crate: Crate, metadata: Dict[Crate, dict], vendored: Optional[Dict[Crate, dict]] = None) -> dict:
    meta = metadata.get(crate)
    if meta is None:
        manifest = _registry_manifest(crate)
        meta = _from_manifest(manifest) if manifest else {}
    folder = os.path.dirname(meta["manifest_path"]) if meta.get("manifest_path") else None
    files = _licence_files(folder, meta.get("license_file")) if folder and os.path.isdir(folder) else []
    state = "files" if files else ("no-files" if folder and os.path.isdir(folder) else "missing")
    texts = (vendored or {}).get(crate)
    if state == "no-files" and texts:
        files, state = texts["files"], "vendored"
    return {
        "licence": meta.get("license") or ("see licence file" if meta.get("license_file") else "unknown here"),
        "source": meta.get("repository") or f"https://crates.io/crates/{crate[0]}/{crate[1]}",
        "files": files,
        "state": state,
        "note": texts["note"] if state == "vendored" else "",
    }


def vendored_texts(repo: str) -> Dict[Crate, dict]:
    """Licence texts kept in the repo for crates whose published crate carries none."""
    index_path = os.path.join(repo, VENDORED, "INDEX.json")
    if not os.path.isfile(index_path):
        return {}
    with open(index_path, encoding="utf-8") as handle:
        entries = json.load(handle)["crates"]
    texts = {}
    for entry in entries:
        folder = os.path.join(repo, VENDORED, entry["folder"])
        files = []
        for name in entry["files"]:
            if name == "SOURCE.txt":
                continue
            with open(os.path.join(folder, name), encoding="utf-8", errors="replace") as handle:
                files.append((name, handle.read()))
        texts[(entry["name"], entry["version"])] = {"files": files, "note": _vendored_note(entry)}
    return texts


def _vendored_note(entry: dict) -> str:
    source, where = entry["source"], f"{VENDORED}/{entry['folder']}/SOURCE.txt".replace(os.sep, "/")
    if source["kind"] == "reconstructed":
        holders = ", ".join(source.get("holders", [])) or "none named"
        return (f"The published crate carries no licence file and none exists upstream, so the text below is "
                f"reconstructed from the SPDX standard text ({', '.join(source['spdx'])}, spdx/license-list-data "
                f"{source['spdx_ref']}: {' '.join(source['urls'])}); copyright holders: {holders}, from "
                f"{source['holders_from']}. Details in {where}.")
    refs = ", ".join([source["ref"], *source.get("extra_refs", [])])
    return (f"The published crate carries no licence file; the texts below are the upstream files from "
            f"{source['repository']} at {refs}: {' '.join(source['urls'])}. Details in {where}.")


def _licence_files(folder: str, named: Optional[str]) -> List[Tuple[str, str]]:
    names = sorted(name for name in os.listdir(folder) if name.upper().startswith(LICENCE_PREFIXES)
                   and os.path.isfile(os.path.join(folder, name)))
    if named and named not in names and os.path.isfile(os.path.join(folder, named)):
        names.append(named)
    files = []
    for name in names:
        with open(os.path.join(folder, name), "r", encoding="utf-8", errors="replace") as handle:
            files.append((name, handle.read()))
    return files
