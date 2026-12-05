"""Keep the .claude skill mirror identical to canonical .agents skills and validate agentskills.io spec."""

from __future__ import annotations

import hashlib
import re
import shutil
from pathlib import Path

CANONICAL = ".agents/skills"
MIRROR = ".claude/skills"
IGNORED_PARTS = {"__pycache__"}
IGNORED_SUFFIXES = {".pyc"}
SKILL_NAME_RE = re.compile(r"^[a-z0-9]+(-[a-z0-9]+)*$")


def _digest(base: Path) -> dict[str, str]:
    out: dict[str, str] = {}
    if not base.is_dir():
        return out
    for path in sorted(base.rglob("*")):
        if not path.is_file() or IGNORED_PARTS & set(path.parts) or path.suffix in IGNORED_SUFFIXES:
            continue
        out[path.relative_to(base).as_posix()] = hashlib.sha256(path.read_bytes()).hexdigest()
    return out


def _parse_frontmatter(text: str) -> dict[str, str] | None:
    lines = text.splitlines()
    if not lines or lines[0].strip() != "---":
        return None
    end_idx = None
    for idx in range(1, len(lines)):
        if lines[idx].strip() == "---":
            end_idx = idx
            break
    if end_idx is None:
        return None

    fields: dict[str, str] = {}
    i = 1
    while i < end_idx:
        line = lines[i]
        if not line.strip() or line.lstrip().startswith("#") or line.startswith((" ", "\t")):
            i += 1
            continue
        if ":" not in line:
            i += 1
            continue
        key, raw_val = line.split(":", 1)
        key = key.strip()
        val = raw_val.strip()
        if val in (">", ">-", "|", "|-"):
            block_lines: list[str] = []
            i += 1
            while i < end_idx and (lines[i].startswith((" ", "\t")) or not lines[i].strip()):
                block_lines.append(lines[i].strip())
                i += 1
            fields[key] = " ".join(part for part in block_lines if part).strip()
            continue
        if len(val) >= 2 and val[0] == val[-1] and val[0] in ("'", '"'):
            val = val[1:-1]
        fields[key] = val
        i += 1
    return fields


def audit_agent_skills_spec(root: Path) -> list[str]:
    """Validate every skill under .agents/skills against the agentskills.io open standard."""
    canon_root = root / CANONICAL
    if not canon_root.is_dir():
        return []
    errors: list[str] = []
    for entry in sorted(canon_root.iterdir()):
        if not entry.is_dir() or entry.name in IGNORED_PARTS or entry.name.startswith("."):
            continue
        skill_md = entry / "SKILL.md"
        rel = f"{CANONICAL}/{entry.name}/SKILL.md"
        if not skill_md.is_file():
            errors.append(f"{rel}: missing required SKILL.md (agentskills.io)")
            continue
        fm = _parse_frontmatter(skill_md.read_text(encoding="utf-8"))
        if fm is None:
            errors.append(f"{rel}: missing YAML frontmatter delimited by --- (agentskills.io)")
            continue
        name = fm.get("name", "").strip()
        desc = fm.get("description", "").strip()
        if not name:
            errors.append(f"{rel}: frontmatter missing required `name`")
        elif len(name) > 64 or not SKILL_NAME_RE.match(name):
            errors.append(f"{rel}: invalid skill name `{name}` (lowercase a-z/0-9/single-hyphen, <=64 chars)")
        elif name != entry.name:
            errors.append(f"{rel}: frontmatter `name` (`{name}`) must match folder `{entry.name}`")
        if not desc:
            errors.append(f"{rel}: frontmatter missing required `description`")
        elif len(desc) > 1024:
            errors.append(f"{rel}: frontmatter `description` exceeds 1024 chars ({len(desc)})")
    return errors


def audit_skill_mirror(root: Path, validate_spec: bool = False) -> dict:
    errors: list[str] = []
    if validate_spec:
        errors.extend(audit_agent_skills_spec(root))
    if not (root / MIRROR).is_dir():  # mirror not adopted in this repository
        return {"errors": errors, "warnings": [], "files_checked": 0}
    canon = _digest(root / CANONICAL)
    mirror = _digest(root / MIRROR)
    if not canon and not mirror:
        return {"errors": errors, "warnings": [], "files_checked": 0}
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
