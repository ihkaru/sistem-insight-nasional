#!/usr/bin/env python3
"""Deterministic Markdown & PDF-Conversion Hygiene Auditor.

Catches messy PDF-to-Markdown artifacts early (hard line-wraps, stray empty
list markers like `1.` / `a.` / `-` on their own line, broken tables,
CRLF/control chars, PDF ligatures, stray `#### [Page N]` headers, and
high-confidence OCR/Indonesian KBBI typos unless marked `[sic]` or quoted
as `tertulis "..."`).
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

SKIP_DIRS = {
    ".git",
    "node_modules",
    "target",
    ".venv",
    "venv",
    "__pycache__",
    "raw_data",
    "sls_chunks",
    "dist",
    "build",
}

SKIP_PREFIXES = (
    "docs/architecture/as-is-generated/",
    "docs/architecture/to-be-generated/",
)

HIGH_CONFIDENCE_TYPOS: tuple[tuple[re.Pattern[str], str], ...] = (
    (re.compile(r"\bStastistik\b", re.I), "Stastistik -> Statistik"),
    (re.compile(r"\bsekotal\b", re.I), "sekotal -> sektoral"),
    (re.compile(r"\bPembangungan\b", re.I), "Pembangungan -> Pembangunan"),
    (re.compile(r"\bPercepata\b", re.I), "Percepata -> Percepatan"),
    (re.compile(r"\bAlahiran\b", re.I), "Alahiran -> Kelahiran"),
    (re.compile(r"\bApakaj\b", re.I), "Apakaj -> Apakah"),
    (re.compile(r"\bMetologi\b", re.I), "Metologi -> Metodologi"),
    (re.compile(r"\bobjektvitas\b", re.I), "objektvitas -> objektivitas"),
    (re.compile(r"\bPenyelenggaran\b", re.I), "Penyelenggaran -> Penyelenggaraan"),
    (re.compile(r"\bPemadan\b", re.I), "Pemadan -> Pemadam"),
    (re.compile(r"\bNoulensi\b", re.I), "Noulensi -> Notulensi"),
    (re.compile(r"\bkongkrit\b", re.I), "kongkrit -> konkret"),
    (re.compile(r"\bstandarisasi\b", re.I), "standarisasi -> standardisasi"),
    (re.compile(r"\baktifitas\b", re.I), "aktifitas -> aktivitas"),
    (re.compile(r"\bpraktek\b", re.I), "praktek -> praktik"),
    (re.compile(r"\bresiko\b", re.I), "resiko -> risiko"),
    (re.compile(r"\bsistim\b", re.I), "sistim -> sistem"),
    (re.compile(r"\banalisa\b", re.I), "analisa -> analisis"),
    (re.compile(r"\bdimana\b", re.I), "dimana -> di mana"),
    (re.compile(r"\bdengan dengan\b", re.I), "duplikasi kata 'dengan dengan'"),
)

PDF_LIGATURES_RE = re.compile(r"[ﬁﬂﬀﬃﬄ]")
CTRL_CHARS_RE = re.compile(r"[\x00-\x08\x0b\x0e-\x1f]")
STRAY_LIST_MARKER_RE = re.compile(r"^\s*(?:\d+\.|[a-z]\.|-)\s*$")
PAGE_MARKER_RE = re.compile(r"^#{1,6}\s*\[Page \d+\]$")
LAYOUT_SPACE_RE = re.compile(r"\S\s{4,}\S")
COLON_HEADER_RE = re.compile(r"^(?:\*\*)?[A-Za-z0-9 /\(\)-]{2,30}(?:\*\*)?\s{2,}:")
PROSE_START_SKIP = re.compile(r"^(#|>|-|\*|\+|\d+\.|\||---|===|<!--|\[!|```|<|!\[|\*\*)")
PROSE_END_OK = (".", ":", "!", "?", ";", ",", "**", "`", ")", "\"", "”", "'", ">", "  ", "-")
SIC_NOTE_RE = re.compile(r"\[sic\]|tertulis\s+\"|pada naskah asli", re.I)


def strip_yaml_frontmatter_lines(lines: list[str]) -> int:
    """Return index of first body line after optional YAML frontmatter."""
    if len(lines) >= 3 and lines[0].strip() == "---":
        for i in range(1, min(len(lines), 80)):
            if lines[i].strip() == "---":
                return i + 1
    return 0


def check_markdown_text(text: str, rel_path: str) -> tuple[list[str], list[str]]:
    """Audit a single Markdown file content. Returns (errors, warnings)."""
    errors: list[str] = []
    warnings: list[str] = []

    if "\r" in text:
        errors.append(f"{rel_path}: contains CR/CRLF line endings (normalize to LF)")
    if "\x0c" in text:
        errors.append(f"{rel_path}: contains form-feed \\x0c PDF page break char")
    if "\ufffd" in text:
        errors.append(f"{rel_path}: contains Unicode replacement char U+FFFD")
    if CTRL_CHARS_RE.search(text):
        errors.append(f"{rel_path}: contains unexpected ASCII control characters")
    if PDF_LIGATURES_RE.search(text):
        errors.append(f"{rel_path}: contains unnormalized PDF ligatures (fi/fl)")

    lines = text.splitlines()
    start_idx = strip_yaml_frontmatter_lines(lines)
    in_code = False
    broken_table_lines: list[int] = []
    stray_markers: list[int] = []
    page_markers: list[int] = []
    layout_space_lines: list[int] = []
    hard_wrap_lines: list[int] = []
    typo_notes: list[str] = []

    for idx in range(start_idx, len(lines)):
        line = lines[idx]
        lineno = idx + 1
        stripped = line.strip()
        if stripped.startswith("```"):
            in_code = not in_code
            continue
        if in_code:
            continue

        if stripped.startswith("|") and not stripped.endswith("|"):
            broken_table_lines.append(lineno)

        if STRAY_LIST_MARKER_RE.match(line):
            stray_markers.append(lineno)

        if PAGE_MARKER_RE.match(stripped):
            page_markers.append(lineno)

        if (
            not stripped.startswith("|")
            and not stripped.startswith(">")
            and not line.startswith("  ")
            and LAYOUT_SPACE_RE.search(line)
            and not COLON_HEADER_RE.match(stripped)
        ):
            layout_space_lines.append(lineno)

        if idx + 1 < len(lines):
            nxt = lines[idx + 1].strip()
            if (
                stripped
                and nxt
                and not PROSE_START_SKIP.match(stripped)
                and not PROSE_START_SKIP.match(nxt)
                and not line.endswith("  ")
                and not stripped.endswith(PROSE_END_OK)
                and re.match(r"^[a-z]", nxt)
            ):
                hard_wrap_lines.append(lineno)

        if not SIC_NOTE_RE.search(line):
            scrubbed = re.sub(r"`[^`]+`", "", line)
            scrubbed = re.sub(r"https?://\S+", "", scrubbed)
            for pat, desc in HIGH_CONFIDENCE_TYPOS:
                if pat.search(scrubbed):
                    typo_notes.append(f"L{lineno} ({desc})")

    if in_code:
        errors.append(f"{rel_path}: unclosed fenced code block (```)")
    if broken_table_lines:
        sample = ", ".join(map(str, broken_table_lines[:5]))
        errors.append(f"{rel_path}: {len(broken_table_lines)} broken Markdown table row(s) (e.g. L{sample})")
    if len(stray_markers) >= 2:
        errors.append(
            f"{rel_path}: {len(stray_markers)} stray empty list marker line(s) from PDF dump (e.g. L{stray_markers[0]})"
        )
    if page_markers:
        errors.append(f"{rel_path}: {len(page_markers)} raw PDF page marker heading(s) `#### [Page N]`")
    if len(layout_space_lines) >= 3:
        errors.append(
            f"{rel_path}: {len(layout_space_lines)} lines with pdftotext column spacing (e.g. L{layout_space_lines[0]})"
        )
    if len(hard_wrap_lines) >= 4:
        errors.append(
            f"{rel_path}: {len(hard_wrap_lines)} forced PDF hard line-wraps mid-sentence (e.g. L{hard_wrap_lines[0]})"
        )
    if typo_notes:
        sample = "; ".join(typo_notes[:4])
        errors.append(f"{rel_path}: {len(typo_notes)} typo/non-baku hit(s): {sample}")

    return errors, warnings


def collect_markdown_files(root: Path, staged_only: bool = False) -> list[Path]:
    if staged_only:
        res = subprocess.run(
            ["git", "diff", "--cached", "--name-only", "--diff-filter=ACM"],
            cwd=root,
            capture_output=True,
            text=True,
            check=False,
        )
        out: list[Path] = []
        for rel in res.stdout.splitlines():
            rel = rel.strip()
            if not rel.endswith(".md"):
                continue
            if any(rel.startswith(pref) for pref in SKIP_PREFIXES):
                continue
            p = root / rel
            if p.is_file():
                out.append(p)
        return out

    collected: list[Path] = []
    for path in sorted(root.rglob("*.md")):
        if any(part in SKIP_DIRS for part in path.parts):
            continue
        rel = path.relative_to(root).as_posix()
        if any(rel.startswith(pref) for pref in SKIP_PREFIXES):
            continue
        collected.append(path)
    return collected


def audit_markdown_hygiene(root: Path, staged_only: bool = False) -> dict:
    """Scan Markdown files in the repository for PDF-conversion & formatting defects."""
    files = collect_markdown_files(root, staged_only=staged_only)
    errors: list[str] = []
    warnings: list[str] = []
    for fp in files:
        rel = fp.relative_to(root).as_posix()
        try:
            text = fp.read_bytes().decode("utf-8")
        except UnicodeDecodeError as exc:
            errors.append(f"{rel}: invalid UTF-8 ({exc})")
            continue
        e, w = check_markdown_text(text, rel)
        errors.extend(e)
        warnings.extend(w)
    return {"files_checked": len(files), "errors": errors, "warnings": warnings}


def main() -> int:
    parser = argparse.ArgumentParser(description="Deterministic Markdown & PDF-conversion hygiene linter.")
    parser.add_argument("--root", type=Path, default=Path.cwd(), help="Repository root")
    parser.add_argument("--staged", action="store_true", help="Check only staged Markdown files")
    parser.add_argument("--json", action="store_true", help="Emit JSON output")
    args = parser.parse_args()

    res = audit_markdown_hygiene(args.root.resolve(), staged_only=args.staged)
    if args.json:
        print(json.dumps(res, indent=2, ensure_ascii=False))
    else:
        print(f"Markdown Hygiene: {res['files_checked']} file(s) checked, {len(res['errors'])} error(s)")
        for err in res["errors"]:
            print(f"  [FAIL] {err}")
    return 1 if res["errors"] else 0


if __name__ == "__main__":
    sys.exit(main())
