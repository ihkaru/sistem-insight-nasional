"""Deterministic Markdown relative link and heading anchor validator."""

from __future__ import annotations

import re
import urllib.parse
from pathlib import Path

FENCED_CODE_RE = re.compile(r"```.*?```|~~~.*?~~~", re.S)
HEADING_RE = re.compile(r"^(#{1,6})\s+(.+?)\s*$", re.M)
MD_LINK_RE = re.compile(r"(?<!!)\[[^\]]+\]\(([^)]+)\)")


def github_slug(heading_text: str) -> str:
    """Approximate GitHub Flavored Markdown heading anchor slug."""
    cleaned = re.sub(r"`([^`]*)`", r"\1", heading_text)
    cleaned = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", cleaned)
    cleaned = re.sub(r"[*_~]", "", cleaned).strip().lower()
    cleaned = re.sub(r"[^\w\s-]", "", cleaned, flags=re.UNICODE)
    cleaned = re.sub(r"\s+", "-", cleaned)
    return cleaned.strip("-")


def extract_anchors(md_text: str) -> set[str]:
    """Return GitHub-style heading anchors from Markdown content (excluding code fences)."""
    stripped = FENCED_CODE_RE.sub("", md_text)
    anchors: set[str] = set()
    counts: dict[str, int] = {}
    for _, title in HEADING_RE.findall(stripped):
        base = github_slug(title)
        if not base:
            continue
        idx = counts.get(base, 0)
        anchors.add(base if idx == 0 else f"{base}-{idx}")
        counts[base] = idx + 1
    return anchors


def iter_governance_markdown_files(root: Path) -> list[Path]:
    """Collect root and docs Markdown files excluding calm docify Docusaurus output."""
    files: list[Path] = []
    for name in ("GEMINI.md", "AGENTS.md", "README.md"):
        candidate = root / name
        if candidate.is_file():
            files.append(candidate)
    docs_dir = root / "docs"
    if docs_dir.is_dir():
        for path in sorted(docs_dir.rglob("*.md")):
            rel = path.relative_to(root).as_posix()
            if rel.startswith("docs/architecture/as-is-generated/"):
                continue
            if rel.startswith("docs/architecture/to-be-generated/"):
                continue
            files.append(path)
    return files


def audit_markdown_links(root: Path, check_anchors: bool = True) -> dict:
    """Validate relative file links and optional #anchors across governed Markdown files."""
    files = iter_governance_markdown_files(root)
    anchor_cache: dict[Path, set[str]] = {}
    errors: list[str] = []
    checked_links = 0

    for md_file in files:
        raw = md_file.read_text(encoding="utf-8", errors="replace")
        body = FENCED_CODE_RE.sub("", raw)
        rel_src = md_file.relative_to(root).as_posix()

        for match in MD_LINK_RE.finditer(body):
            target = match.group(1).strip()
            if not target or target.startswith(("http://", "https://", "mailto:", "tel:")):
                continue
            checked_links += 1
            path_part, _, anchor = target.partition("#")
            path_part = urllib.parse.unquote(path_part.split("?")[0].strip())

            if not path_part:
                resolved = md_file
            else:
                resolved = (md_file.parent / path_part).resolve()

            try:
                resolved.relative_to(root.resolve())
            except ValueError:
                errors.append(f"{rel_src}: link escapes repo root -> {target}")
                continue

            if not resolved.exists():
                errors.append(f"{rel_src}: broken relative target -> {target}")
                continue

            if check_anchors and anchor and resolved.is_file() and resolved.suffix.lower() == ".md":
                if resolved not in anchor_cache:
                    anchor_cache[resolved] = extract_anchors(
                        resolved.read_text(encoding="utf-8", errors="replace")
                    )
                norm_anchor = urllib.parse.unquote(anchor).strip().lower()
                if norm_anchor not in anchor_cache[resolved]:
                    errors.append(f"{rel_src}: missing heading anchor #{anchor} in {resolved.relative_to(root).as_posix()}")

    return {
        "files_checked": len(files),
        "links_checked": checked_links,
        "errors": errors,
    }
