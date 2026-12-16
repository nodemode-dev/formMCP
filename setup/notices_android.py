import argparse
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FORMSLOT_LINE = "The FormSlot code in Android builds of this app is licensed under GPL-3.0. Source: https://github.com/nodemode-dev/formslot"
RULE = "=" * 78


def section(title, body):
    return f"{RULE}\n{title}\n{RULE}\n\n{body.rstrip()}\n\n"


def main():
    parser = argparse.ArgumentParser(description="THIRD-PARTY-NOTICES.txt for FormMCP's Android build")
    parser.add_argument("--formslot", required=True, help="the FormSlot checkout the APK's libformslot.so was built from")
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    formslot = Path(args.formslot)
    own = (ROOT / "THIRD-PARTY-NOTICES.txt").read_text(encoding="utf-8")
    parts = [
        section("FormMCP for Android", "FormMCP is licensed under the GNU General Public License 3.0 only (LICENSE).\nThe Android build carries formmcp-cli (libformmcp_cli.so) and FormSlot (libformslot.so) as separate programs."),
        section("FormSlot", FORMSLOT_LINE + "\nFormSlot runs as its own program that FormMCP starts and talks to over MCP on stdio; it is not linked into FormMCP."),
        section("FormMCP's third-party work", own),
    ]
    slot_notices = formslot / "THIRD-PARTY-NOTICES.txt"
    if slot_notices.is_file():
        parts.append(section("FormSlot's third-party work", slot_notices.read_text(encoding="utf-8")))
    slot_licence = formslot / "LICENSE"
    if slot_licence.is_file():
        parts.append(section("FormSlot's licence", slot_licence.read_text(encoding="utf-8")))
    elif not slot_notices.is_file():
        print(f"notices: {formslot} has neither LICENSE nor THIRD-PARTY-NOTICES.txt", file=sys.stderr)
        sys.exit(1)
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("".join(parts), encoding="utf-8")
    print(f"notices: {out} written")


if __name__ == "__main__":
    main()
