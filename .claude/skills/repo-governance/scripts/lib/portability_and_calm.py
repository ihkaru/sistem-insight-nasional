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


CALM_MODEL_DOC_PAIRS = (
    ("architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json", "docs/architecture/as-is-generated/docs"),
    ("architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json", "docs/architecture/to-be-generated/l1/docs"),
    ("architecture/to-be/subsystems/l2-01-sumber-data-nasional-daerah.architecture.json", "docs/architecture/to-be-generated/l2-01/docs"),
    ("architecture/to-be/subsystems/l2-02-enklave-mikro-bps.architecture.json", "docs/architecture/to-be-generated/l2-02/docs"),
    ("architecture/to-be/subsystems/l2-03-hub-agent-dan-backend.architecture.json", "docs/architecture/to-be-generated/l2-03/docs"),
    ("architecture/to-be/subsystems/l2-04-delivery-hilir-epss.architecture.json", "docs/architecture/to-be-generated/l2-04/docs"),
)


def _check_generated_doc_parity(root: Path, json_rel: str, docs_rel: str, errors: list[str], warnings: list[str]) -> None:
    """Verify generated CALM docs and flow SVGs match node/rel/flow IDs in JSON cleanly."""
    model_path = root / json_rel
    docs_dir = root / docs_rel
    if not model_path.is_file():
        return
    index_md = docs_dir / "index.md"
    if not index_md.is_file():
        errors.append(f"missing {docs_rel}/index.md for {json_rel} (run bun run calm:docify:all)")
        return
    if model_path.stat().st_mtime > index_md.stat().st_mtime + 60:
        warnings.append(f"{json_rel} is newer than {docs_rel}/index.md; run bun run calm:docify:all")

    try:
        data = json.loads(model_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError:
        return
    json_nodes = {n["unique-id"] for n in data.get("nodes", []) if n.get("unique-id")}
    json_rels = {r["unique-id"] for r in data.get("relationships", []) if r.get("unique-id")}
    json_flows = {f["unique-id"] for f in data.get("flows", []) if f.get("unique-id")}
    if not (json_nodes or json_rels or json_flows):
        return  # Minimal fixture repo without generated CALM tree

    if not (docs_dir / "_diagrams" / "index-1.svg").is_file():
        errors.append(f"missing overview SVG {docs_rel}/_diagrams/index-1.svg for {json_rel} (run bun run calm:docify:all)")

    nodes_dir = docs_dir / "nodes"
    gen_nodes = {p.stem for p in nodes_dir.glob("*.md")} if nodes_dir.is_dir() else set()
    if gen_nodes != json_nodes:
        errors.append(f"{json_rel} node IDs out of sync with {docs_rel}/nodes (missing={sorted(json_nodes - gen_nodes)[:3]}, stale={sorted(gen_nodes - json_nodes)[:3]})")

    rels_dir = docs_dir / "relationships"
    gen_rels = {p.stem for p in rels_dir.glob("*.md")} if rels_dir.is_dir() else set()
    if gen_rels != json_rels:
        errors.append(f"{json_rel} relationship IDs out of sync with {docs_rel}/relationships")

    flows_dir = docs_dir / "flows"
    gen_flows = {p.stem for p in flows_dir.glob("*.md")} if flows_dir.is_dir() else set()
    if gen_flows != json_flows:
        errors.append(f"{json_rel} flow IDs out of sync with {docs_rel}/flows")
    for fid in sorted(json_flows):
        if not (flows_dir / "_diagrams" / f"{fid}-1.svg").is_file():
            errors.append(f"missing flow SVG {docs_rel}/flows/_diagrams/{fid}-1.svg (run bun run calm:docify:all)")


def audit_calm_sync(root: Path, run_cli: bool = True) -> dict:
    """Verify CALM docs/SVG structural parity, actor-registry linkage, and optionally run calm validate."""
    errors: list[str] = []
    warnings: list[str] = []

    asis_json = root / "architecture" / "as-is" / "ssn-sdi-mempawah-as-is.architecture.json"
    url_map = root / "architecture" / "url-mapping.json"

    if not asis_json.is_file():
        errors.append("missing architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json")

    for json_rel, docs_rel in CALM_MODEL_DOC_PAIRS:
        _check_generated_doc_parity(root, json_rel, docs_rel, errors, warnings)

    errors.extend(audit_calm_actor_registry_linkage(root))

    cli_status = "skipped"
    if run_cli and asis_json.is_file() and url_map.is_file():
        calm_bin = root / "node_modules" / ".bin" / "calm"
        cmd_prefix = [str(calm_bin)] if calm_bin.exists() else (["calm"] if shutil.which("calm") else None)
        if cmd_prefix:
            failed = []
            for arch_file in sorted((root / "architecture").rglob("*.architecture.json")):
                proc = subprocess.run(
                    cmd_prefix + ["validate", "-a", str(arch_file), "-u", str(url_map), "--strict", "-f", "pretty"],
                    cwd=root,
                    capture_output=True,
                    text=True,
                )
                if proc.returncode != 0:
                    failed.append(f"{arch_file.relative_to(root)}:\n{proc.stdout}\n{proc.stderr}".strip())
            timeline_file = root / "architecture" / "timelines" / "ssn-sdi-mempawah.timeline.json"
            if timeline_file.is_file():
                proc = subprocess.run(
                    cmd_prefix + ["validate", "--timeline", str(timeline_file), "-u", str(url_map), "--strict", "-f", "pretty"],
                    cwd=root,
                    capture_output=True,
                    text=True,
                )
                if proc.returncode != 0:
                    failed.append(f"{timeline_file.relative_to(root)}:\n{proc.stdout}\n{proc.stderr}".strip())
            cli_status = "passed" if not failed else "failed"
            if failed:
                errors.append("calm validate --strict failed:\n" + "\n".join(failed))
        else:
            cli_status = "calm_binary_not_found"
            warnings.append("calm CLI binary not installed locally (run bun install)")

    return {"calm_validate": cli_status, "errors": errors, "warnings": warnings}
