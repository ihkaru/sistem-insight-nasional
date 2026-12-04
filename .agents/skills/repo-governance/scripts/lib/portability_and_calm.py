"""Portability leak detector, secret pattern check, and CALM sync audit."""

from __future__ import annotations

import json
import re
import shutil
import subprocess
from pathlib import Path

LEAK_PATTERNS = [
    ("local_root_path", re.compile(r"(?<![A-Za-z0-9_])/root/")),
    ("local_home_path", re.compile(r"(?<![A-Za-z0-9_])/home/[A-Za-z0-9_.-]+/")),
    ("termux_path", re.compile(r"/data/data/com\.termux")),
    ("tilde_gemini_path", re.compile(r"~/\.gemini")),
    ("file_scheme_uri", re.compile(r"file:///[A-Za-z0-9_./-]+")),
]

SECRET_PATTERNS = [
    ("github_pat", re.compile(r"\b(?:ghp|gho|ghu|ghs|github_pat)_[A-Za-z0-9_]{20,}\b")),
    ("private_key_block", re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----")),
]

TEXT_EXTS = {".md", ".json", ".yml", ".yaml", ".py", ".ts", ".js", ".mjs", ".txt", ".sh"}
ENTITY_ID_TAG_RE = re.compile(r"\(([a-z0-9-]+)\)\s*$")


def _iter_governed_text_files(root: Path) -> list[Path]:
    """Iterate governed non-generated text files in the repository."""
    skip_prefixes = (
        "node_modules/",
        ".git/",
        "docs/architecture/as-is-generated/",
        "docs/architecture/to-be-generated/",
        ".agents/skills/repo-governance/scripts/",
        ".claude/skills/repo-governance/scripts/",
    )
    results: list[Path] = []
    for p in sorted(root.rglob("*")):
        if not p.is_file() or p.suffix.lower() not in TEXT_EXTS:
            continue
        rel = p.relative_to(root).as_posix()
        if rel.startswith(skip_prefixes):
            continue
        results.append(p)
    return results


def audit_portability_and_secrets(root: Path) -> dict:
    """Scan governed files for machine-local path leaks and credential patterns."""
    errors: list[str] = []
    files = _iter_governed_text_files(root)

    for p in files:
        rel = p.relative_to(root).as_posix()
        content = p.read_text(encoding="utf-8", errors="replace")
        for lineno, line in enumerate(content.splitlines(), 1):
            for name, pat in LEAK_PATTERNS + SECRET_PATTERNS:
                if pat.search(line):
                    errors.append(f"{rel}:{lineno}: portability/secret violation ({name})")
                    break

    return {"files_scanned": len(files), "errors": errors}


def audit_calm_actor_registry_linkage(root: Path) -> list[str]:
    """Verify every CALM actor node maps cleanly to an entity_id in actor-registry.json."""
    reg_path = root / "docs" / "references" / "00-index" / "actor-registry.json"
    arch_dir = root / "architecture"
    if not reg_path.is_file() or not arch_dir.is_dir():
        return []

    try:
        reg_data = json.loads(reg_path.read_text(encoding="utf-8"))
    except Exception as exc:  # noqa: BLE001
        return [f"unable to parse actor-registry.json for CALM cross-check: {exc}"]

    known_ids = {
        a.get("entity_id") for a in reg_data.get("actors", []) if a.get("entity_id")
    }
    errors: list[str] = []
    for arch_file in sorted(arch_dir.rglob("*.architecture.json")):
        rel = arch_file.relative_to(root).as_posix()
        try:
            arch = json.loads(arch_file.read_text(encoding="utf-8"))
        except Exception:  # noqa: BLE001
            continue
        for node in arch.get("nodes", []):
            if node.get("node-type") != "actor":
                continue
            name = node.get("name", "")
            m = ENTITY_ID_TAG_RE.search(name)
            if not m:
                errors.append(
                    f"{rel}: actor node `{node.get('unique-id')}` missing canonical `(entity_id)` suffix in name"
                )
                continue
            entity_id = m.group(1)
            if entity_id not in known_ids:
                errors.append(
                    f"{rel}: actor node `{node.get('unique-id')}` references unknown entity_id `{entity_id}`"
                )
    return errors


def audit_calm_sync(root: Path, run_cli: bool = True) -> dict:
    """Verify CALM docs presence, actor-registry linkage, and optionally run calm validate."""
    errors: list[str] = []
    warnings: list[str] = []

    asis_json = root / "architecture" / "as-is" / "ssn-sdi-mempawah-as-is.architecture.json"
    asis_doc = root / "docs" / "architecture" / "as-is-generated" / "docs" / "index.md"
    url_map = root / "architecture" / "url-mapping.json"

    if not asis_json.is_file():
        errors.append("missing architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json")
    if not asis_doc.is_file():
        errors.append("missing docs/architecture/as-is-generated/docs/index.md (run bun run calm:docify)")
    elif asis_json.is_file() and asis_json.stat().st_mtime > asis_doc.stat().st_mtime + 60:
        warnings.append("As-Is CALM JSON is newer than as-is-generated/docs/index.md; consider running bun run calm:docify")

    errors.extend(audit_calm_actor_registry_linkage(root))

    cli_status = "skipped"
    if run_cli and asis_json.is_file() and url_map.is_file():
        calm_bin = root / "node_modules" / ".bin" / "calm"
        cmd_prefix = [str(calm_bin)] if calm_bin.exists() else (["calm"] if shutil.which("calm") else None)
        if cmd_prefix:
            proc = subprocess.run(
                cmd_prefix + ["validate", "-a", str(asis_json), "-u", str(url_map), "--strict", "-f", "pretty"],
                cwd=root,
                capture_output=True,
                text=True,
            )
            cli_status = "passed" if proc.returncode == 0 else "failed"
            if proc.returncode != 0:
                errors.append(f"calm validate --strict failed:\n{proc.stdout}\n{proc.stderr}".strip())
        else:
            cli_status = "calm_binary_not_found"
            warnings.append("calm CLI binary not installed locally (run bun install)")

    return {"calm_validate": cli_status, "errors": errors, "warnings": warnings}
