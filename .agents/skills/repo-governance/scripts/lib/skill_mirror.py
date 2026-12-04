"""Keep the .claude skill mirror identical to the canonical .agents skills."""

from __future__ import annotations

import hashlib
import shutil
from pathlib import Path

CANONICAL = ".agents/skills"
MIRROR = ".claude/skills"
IGNORED_PARTS = {"__pycache__"}
IGNORED_SUFFIXES = {".pyc"}


def _digest(base: Path) -> dict[str, str]:
    out: dict[str, str] = {}
    if not base.is_dir():
        return out
    for path in sorted(base.rglob("*")):
        if not path.is_file() or IGNORED_PARTS & set(path.parts) or path.suffix in IGNORED_SUFFIXES:
            continue
        out[path.relative_to(base).as_posix()] = hashlib.sha256(path.read_bytes()).hexdigest()
    return out


def audit_skill_mirror(root: Path) -> dict:
    errors: list[str] = []
    if not (root / MIRROR).is_dir():  # mirror not adopted in this repository
        return {"errors": [], "warnings": [], "files_checked": 0}
    canon = _digest(root / CANONICAL)
    mirror = _digest(root / MIRROR)
    if not canon and not mirror:
        return {"errors": [], "warnings": [], "files_checked": 0}
    for rel in sorted(set(canon) | set(mirror)):
        if rel not in mirror:
            errors.append(f"{MIRROR}/{rel} missing (run `bun run skills:sync`)")
        elif rel not in canon:
            errors.append(f"{MIRROR}/{rel} has no canonical counterpart in {CANONICAL}")
        elif canon[rel] != mirror[rel]:
            errors.append(f"{MIRROR}/{rel} differs from {CANONICAL}/{rel} (run `bun run skills:sync`)")
    return {"errors": errors, "warnings": [], "files_checked": len(canon)}


def sync_skill_mirror(root: Path) -> list[str]:
    """Copy canonical skills over the mirror. Returns the relative paths written."""
    canon_root, mirror_root = root / CANONICAL, root / MIRROR
    canon = _digest(canon_root)
    mirror = _digest(mirror_root)
    written: list[str] = []
    for rel, digest in canon.items():
        if mirror.get(rel) != digest:
            dest = mirror_root / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(canon_root / rel, dest)
            written.append(rel)
    for rel in set(mirror) - set(canon):
        (mirror_root / rel).unlink()
        written.append(f"-{rel}")
    return sorted(written)
