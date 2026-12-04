#!/usr/bin/env python3
"""Copy .agents/skills over .claude/skills so the mirror never drifts."""

from __future__ import annotations

import sys
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPT_DIR))

from lib.skill_mirror import sync_skill_mirror


def main() -> int:
    cur = Path.cwd().resolve()
    root = next((c for c in [cur, *cur.parents] if (c / ".git").exists() and (c / "package.json").is_file()), cur)
    written = sync_skill_mirror(root)
    print(f"skills:sync wrote {len(written)} file(s)")
    for rel in written:
        print(f"  {rel}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
