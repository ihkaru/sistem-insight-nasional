#!/usr/bin/env python3
"""Regenerate (or --check) the deadline calendar Markdown from kalender-tenggat.json."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPT_DIR))

from lib.calendar_core import CALENDAR_MD_REL, load_calendar
from lib.calendar_render import render_markdown


def find_repo_root(start: Path | None = None) -> Path:
    cur = (start or Path.cwd()).resolve()
    for candidate in [cur, *cur.parents]:
        if (candidate / ".git").exists() and (candidate / "package.json").is_file():
            return candidate
    return Path.cwd().resolve()


def main() -> int:
    parser = argparse.ArgumentParser(description="Build the deadline calendar Markdown.")
    parser.add_argument("--root", type=Path, default=None)
    parser.add_argument("--check", action="store_true", help="Exit 1 if the committed Markdown is stale (no write)")
    args = parser.parse_args()
    root = args.root.resolve() if args.root else find_repo_root()
    rendered = render_markdown(root, load_calendar(root))
    target = root / CALENDAR_MD_REL
    if args.check:
        current = target.read_text(encoding="utf-8") if target.is_file() else ""
        if current != rendered:
            print(f"STALE: {CALENDAR_MD_REL} (run `bun run calendar:build`)", file=sys.stderr)
            return 1
        print(f"OK: {CALENDAR_MD_REL} is up to date")
        return 0
    target.write_text(rendered, encoding="utf-8")
    print(f"Wrote {CALENDAR_MD_REL}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
