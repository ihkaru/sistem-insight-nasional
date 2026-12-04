#!/usr/bin/env python3
"""Verify the committed CALM documentation matches the model, including exported diagrams.

Runs `calm docify --export-diagrams svg` into a temporary directory (no repo side effects) and checks:
every diagram rendered, no render warnings, and the generated file set equals the committed one.
It needs a browser and ~20s, so it is a CI/on-demand gate, not a pre-commit guard.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

CALM_ARGS = ["-a", "architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json", "-u", "architecture/url-mapping.json"]
COMMITTED_REL = "docs/architecture/as-is-generated"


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
        problems.append(f"committed docs miss generated files (run `bun run calm:docify:svg`): {sorted(generated - committed)[:5]}")
    if committed - generated:
        problems.append(f"committed docs have stale files not generated: {sorted(committed - generated)[:5]}")
    return problems


def main() -> int:
    parser = argparse.ArgumentParser(description="Check CALM docs and diagrams against the model.")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    cur = Path.cwd().resolve()
    root = next((c for c in [cur, *cur.parents] if (c / ".git").exists() and (c / "package.json").is_file()), cur)
    with tempfile.TemporaryDirectory() as tmp:
        proc = subprocess.run(
            ["bunx", "calm", "docify", *CALM_ARGS, "-o", tmp, "--clear-output-directory", "--export-diagrams", "svg", "--diagram-render-timeout", "15000"],
            cwd=root, capture_output=True, text=True, check=False,
        )
        parsed = parse_docify_output(proc.stdout + proc.stderr)
        problems = judge(parsed, file_set(Path(tmp)), file_set(root / COMMITTED_REL))
        if proc.returncode != 0:
            problems.append(f"calm docify exited {proc.returncode}")
    report = {"ok": not problems, "parsed": parsed, "problems": problems}
    print(json.dumps(report, ensure_ascii=False, indent=2) if args.json else f"diagrams {parsed['exported']}/{parsed['total']} | problems: {len(problems)}\n" + "\n".join(f"  {p}" for p in problems))
    return 0 if report["ok"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
