#!/usr/bin/env python3
"""./formmcp agents sync [--check]: agents/manifest.json, what formMCP offers agents, written from the MCP server itself.

--check changes nothing and exits 1 when the file no longer says what the code does.
"""

from __future__ import annotations

import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "agents" / "manifest.json"
SKILLS = ROOT / ".claude" / "skills"
APP = "formMCP"


def ask(*args: str, feed: str = "") -> str:
    script = [str(ROOT / "formmcp.bat")] if os.name == "nt" else [str(ROOT / "formmcp")]
    run = subprocess.run([*script, *args], input=feed, capture_output=True, text=True, cwd=ROOT, timeout=1800)
    if run.returncode != 0:
        sys.exit(f"agents: formmcp {' '.join(args)} failed:\n{run.stderr}")
    return run.stdout


def tools() -> list[dict]:
    hello = {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "agents-sync", "version": "1"}}}
    lines = ask("run", "mcp", feed="".join(json.dumps(m) + "\n" for m in (hello, {"jsonrpc": "2.0", "id": 2, "method": "tools/list"})))
    for line in lines.splitlines():
        found = json.loads(line)
        if found.get("id") == 2:
            return found["result"]["tools"]
    sys.exit("agents: the MCP server did not answer tools/list")


def launch() -> dict:
    conf = json.loads((ROOT / "src-tauri" / "tauri.conf.json").read_text(encoding="utf-8"))
    crate = re.search(r'(?m)^name = "([^"]+)"', (ROOT / "src-tauri" / "Cargo.toml").read_text(encoding="utf-8"))
    if not crate:
        sys.exit("agents: src-tauri/Cargo.toml no longer names its package")
    return {"binary": conf.get("mainBinaryName") or crate.group(1), "args": ["run", "mcp"]}


def extensions() -> dict:
    api = re.search(r'(?m)^pub const API: &str = "([^"]+)";$', (ROOT / "core" / "src" / "extensions.rs").read_text(encoding="utf-8"))
    if not api:
        sys.exit("agents: core/src/extensions.rs no longer names its extension API")
    return {"host_api": api.group(1)}


def skills() -> list[dict]:
    out = []
    for folder in sorted(p for p in SKILLS.iterdir() if (p / "SKILL.md").is_file()):
        subs = folder / "sub-skills"
        names = sorted(p.name for p in subs.iterdir() if (p / "SUB-SKILL.md").is_file()) if subs.is_dir() else []
        out.append({"name": folder.name, "sub_skills": names})
    return out


def text() -> str:
    listed, about = tools(), json.loads(ask("run", "mcp", "--check"))
    if about["tools"] != len(listed):
        sys.exit(f"agents: --check counts {about['tools']} tools and tools/list gives {len(listed)}; run this with no app set to always show its tools")
    doc = {
        "format": "form-agent-manifest",
        "version": 1,
        "app": APP,
        "mcp": {
            "tools": [t["name"] for t in listed],
            "read_only": [t["name"] for t in listed if t.get("annotations", {}).get("readOnlyHint")],
            "approval_gated": [],
            "transports": about["transports"],
            "launch": launch(),
        },
        "skills": skills(),
        "dock": {"present": False, "positions": [], "tabs": []},
        "extensions": extensions(),
    }
    return json.dumps(doc, indent=2) + "\n"


def main(argv: list[str]) -> int:
    if argv[:1] != ["sync"]:
        print(__doc__)
        return 0 if argv[:1] in ([], ["-h"], ["--help"]) else 2
    os.environ["FORMMCP_EXPOSE"] = ""
    now = text()
    same = MANIFEST.exists() and MANIFEST.read_text(encoding="utf-8") == now
    if "--check" in argv:
        print("agents: in step" if same else "agents: agents/manifest.json drifted (run ./formmcp agents sync)")
        return 0 if same else 1
    if not same:
        MANIFEST.parent.mkdir(parents=True, exist_ok=True)
        MANIFEST.write_text(now, encoding="utf-8")
    print("agents: " + ("already in step" if same else "updated agents/manifest.json"))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
