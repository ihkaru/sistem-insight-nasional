#!/usr/bin/env python3
"""Deterministic repository governance, anti-drift, and CALM sync verifier."""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPT_DIR))

from lib.attribution_audit import audit_attribution
from lib.calendar_audit import audit_calendar
from lib.calm_diagram_safety import audit_calm_diagram_safety
from lib.evidence_audit import audit_evidence_files
from lib.facts_audit import audit_facts
from lib.guard_registry import audit_guard_registry
from lib.markdown_hygiene import audit_markdown_hygiene
from lib.markdown_links import audit_markdown_links
from lib.pg_first_audit import audit_pg_first
from lib.portability_and_calm import audit_calm_sync, audit_portability_and_secrets
from lib.references_audit import audit_references_and_json
from lib.roadmap_audit import audit_roadmap
from lib.root_docs_audit import audit_root_governance_docs
from lib.skill_mirror import audit_skill_mirror


def find_repo_root(start: Path | None = None) -> Path:
    """Locate repository root cleanly via .git or package.json."""
    cur = (start or Path.cwd()).resolve()
    for candidate in [cur, *cur.parents]:
        if (candidate / ".git").exists() and (candidate / "package.json").is_file():
            return candidate
    return Path.cwd().resolve()


def run_all_checks(root: Path, with_calm: bool = False, check_anchors: bool = True) -> dict:
    """Execute all deterministic governance audits and aggregate errors/warnings."""
    results = {
        "root_docs": audit_root_governance_docs(root),
        "markdown_links": audit_markdown_links(root, check_anchors=check_anchors),
        "roadmap": audit_roadmap(root),
        "references": audit_references_and_json(root),
        "portability": audit_portability_and_secrets(root),
        "calm": audit_calm_sync(root, run_cli=with_calm),
        "calm_diagram_safety": audit_calm_diagram_safety(root),
        "calendar": audit_calendar(root),
        "facts": audit_facts(root),
        "evidence": audit_evidence_files(root),
        "guard_registry": audit_guard_registry(root),
        "skill_mirror": audit_skill_mirror(root, validate_spec=True),
        "attribution": audit_attribution(root),
        "pg_first": audit_pg_first(root),
        "markdown_hygiene": audit_markdown_hygiene(root),
    }
    errors: list[str] = []
    warnings: list[str] = []
    for section, payload in results.items():
        for err in payload.get("errors", []):
            errors.append(f"[{section}] {err}")
        for warn in payload.get("warnings", []):
            warnings.append(f"[{section}] {warn}")

    return {
        "ok": len(errors) == 0,
        "error_count": len(errors),
        "warning_count": len(warnings),
        "errors": errors,
        "warnings": warnings,
        "sections": results,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Deterministic repo governance & anti-drift verifier.")
    parser.add_argument("--root", type=Path, default=None, help="Repository root directory")
    parser.add_argument("--json", action="store_true", help="Emit machine-readable JSON output")
    parser.add_argument("--with-calm", action="store_true", help="Also execute `calm validate --strict`")
    parser.add_argument("--strict-warnings", action="store_true", help="Fail (exit 1) when warnings exist")
    parser.add_argument("--no-anchors", action="store_true", help="Skip heading #anchor slug validation")
    args = parser.parse_args()

    root = args.root.resolve() if args.root else find_repo_root()
    report = run_all_checks(root, with_calm=args.with_calm, check_anchors=not args.no_anchors)

    if args.json:
        print(json.dumps(report, indent=2, ensure_ascii=False))
    else:
        rm = report["sections"]["roadmap"]
        lk = report["sections"]["markdown_links"]
        rf = report["sections"]["references"]
        pt = report["sections"]["portability"]
        print(f"Governance Audit: {root}")
        print(
            f"- Docs & Links: {lk['files_checked']} files, {lk['links_checked']} relative links checked"
        )
        print(
            f"- Roadmap PH-*: {rm.get('done_checklist_items', 0)}/{rm.get('total_checklist_items', 0)} items done "
            f"({rm.get('expanded_phase_count', 0)} expanded PH IDs)"
        )
        print(f"- References: {rf['json_checked']} JSON files, {rf['pdf_checked']} PDFs checked")
        print(f"- Portability: {pt['files_scanned']} governed text files scanned")
        print(f"- Calendar: {report['sections']['calendar']['events_checked']} events, evidence snippets verified")
        print(f"- Derived facts: {report['sections']['facts'].get('assertions_checked', 0)} numeric claims checked")
        print(f"- Evidence data: {report['sections']['evidence']['entries_checked']} entries quote archived text")
        print(f"- Guard registry: {report['sections']['guard_registry']['guards_checked']} guards classified")
        att = report["sections"]["attribution"]
        print(
            f"- Attribution: {att['callsites_checked']} visual callsites, "
            f"{att['rust_charts_checked']} Rust charts, {att['markdown_tables_checked']} editorial tables verified"
        )
        pg = report["sections"]["pg_first"]
        print(
            f"- PG-First Analytics: {pg['handlers_checked']} live handlers, "
            f"{pg['svelte_files_checked']} Svelte files verified (0 static hardcodes)"
        )
        mh = report["sections"]["markdown_hygiene"]
        print(f"- Markdown hygiene: {mh['files_checked']} Markdown files checked ({len(mh['errors'])} error(s))")
        print(f"- Summary: {report['error_count']} error(s), {report['warning_count']} warning(s)")
        for err in report["errors"]:
            print(f"  ERROR: {err}")
        for warn in report["warnings"]:
            print(f"  WARN : {warn}")

    if not report["ok"]:
        return 1
    if args.strict_warnings and report["warning_count"] > 0:
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
