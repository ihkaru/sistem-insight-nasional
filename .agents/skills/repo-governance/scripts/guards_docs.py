#!/usr/bin/env python3
"""Regenerate the guard table inside docs/architecture/04-penjagaan-deterministik.md from the registry."""

from __future__ import annotations

import sys
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPT_DIR))

from lib.guard_registry import sync_policy_doc


def main() -> int:
    cur = Path.cwd().resolve()
    root = next((c for c in [cur, *cur.parents] if (c / ".git").exists() and (c / "package.json").is_file()), cur)
    print("guards:docs updated the policy table" if sync_policy_doc(root) else "guards:docs: already up to date")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
