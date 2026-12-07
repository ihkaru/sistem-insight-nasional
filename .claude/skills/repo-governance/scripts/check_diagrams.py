#!/usr/bin/env python3
"""Verify the committed CALM documentation matches all models (As-Is + To-Be L1/L2), including exported SVGs.

Runs `calm docify --export-diagrams svg` into temporary directories (no repo side effects) and checks:
every diagram rendered, no render warnings, and every generated file set equals the committed one.
It needs a headless Chromium browser (~60s across all 6 models), so it is a CI/on-demand gate.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path

CALM_TARGETS = [
    ("as-is", "architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json", "docs/architecture/as-is-generated"),
    ("to-be-l1", "architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json", "docs/architecture/to-be-generated/l1"),
    ("to-be-l2-01", "architecture/to-be/subsystems/l2-01-sumber-data-nasional-daerah.architecture.json", "docs/architecture/to-be-generated/l2-01"),
    ("to-be-l2-02", "architecture/to-be/subsystems/l2-02-enklave-mikro-bps.architecture.json", "docs/architecture/to-be-generated/l2-02"),
    ("to-be-l2-03", "architecture/to-be/subsystems/l2-03-hub-agent-dan-backend.architecture.json", "docs/architecture/to-be-generated/l2-03"),
    ("to-be-l2-04", "architecture/to-be/subsystems/l2-04-delivery-hilir-epss.architecture.json", "docs/architecture/to-be-generated/l2-04"),
]
URL_MAP_REL = "architecture/url-mapping.json"


def parse_docify_output(text: str) -> dict:
    """Pure parser for docify logs: exported/total diagram counts and render warnings."""
    match = re.search(r"Exported (\d+)/(\d+) diagrams", text)
    return {
        "exported": int(match.group(1)) if match else 0,
        "total": int(match.group(2)) if match else 0,
        "render_failures": re.findall(r"Failed to render mermaid diagram[^\n]*", text),
    }


def file_set(base: Path) -> set[str]:
    return {p.relative_to(base).as_posix() for p in base.rglob("*") if p.is_file()} if base.is_dir() else set()


def judge(parsed: dict, generated: set[str], committed: set[str]) -> list[str]:
    problems: list[str] = []
    if parsed["total"] == 0:
        problems.append("docify reported no diagrams (renderer unavailable?)")
    if parsed["exported"] != parsed["total"]:
        problems.append(f"only {parsed['exported']}/{parsed['total']} diagrams exported")
    problems += parsed["render_failures"]
    if generated - committed:
        problems.append(f"committed docs miss generated files (run `bun run calm:docify:all`): {sorted(generated - committed)[:5]}")
    if committed - generated:
        problems.append(f"committed docs have stale files not generated: {sorted(committed - generated)[:5]}")
    return problems


def main() -> int:
    parser = argparse.ArgumentParser(description="Check all CALM docs and SVG diagrams against the models.")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--target", help="Optional target key (e.g. as-is, to-be-l1, to-be-l2-03)")
    args = parser.parse_args()
    cur = Path.cwd().resolve()
    root = next((c for c in [cur, *cur.parents] if (c / ".git").exists() and (c / "package.json").is_file()), cur)

    selected = [t for t in CALM_TARGETS if not args.target or t[0] == args.target]
    all_problems: list[str] = []
    target_reports = []
    total_exported = 0
    total_diagrams = 0

    for key, arch_rel, committed_rel in selected:
        with tempfile.TemporaryDirectory() as tmp:
            proc = subprocess.run(
                [
                    "bunx", "calm", "docify",
                    "-a", arch_rel, "-u", URL_MAP_REL,
                    "-o", tmp, "--clear-output-directory",
                    "--export-diagrams", "svg", "--diagram-render-timeout", "15000",
                ],
                cwd=root, capture_output=True, text=True, check=False,
            )
            parsed = parse_docify_output(proc.stdout + proc.stderr)
            problems = [f"[{key}] {p}" for p in judge(parsed, file_set(Path(tmp)), file_set(root / committed_rel))]
            if proc.returncode != 0:
                problems.append(f"[{key}] calm docify exited {proc.returncode}")
            total_exported += parsed["exported"]
            total_diagrams += parsed["total"]
            all_problems.extend(problems)
            target_reports.append({"target": key, "parsed": parsed, "problems": problems})

    report = {
        "ok": not all_problems,
        "exported": total_exported,
        "total": total_diagrams,
        "targets": target_reports,
        "problems": all_problems,
    }
    if args.json:
        print(json.dumps(report, ensure_ascii=False, indent=2))
    else:
        print(f"diagrams {total_exported}/{total_diagrams} ({len(selected)} CALM models) | problems: {len(all_problems)}")
        for p in all_problems:
            print(f"  {p}")
    return 0 if report["ok"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
