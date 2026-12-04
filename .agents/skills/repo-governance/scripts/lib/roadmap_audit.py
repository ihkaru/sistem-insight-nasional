"""Deterministic roadmap PH-xxxx integrity and progress auditor."""

from __future__ import annotations

import re
from pathlib import Path

PHASE_LINE_RE = re.compile(
    r"^\s*-\s*\[(?P<state>[ xX])\]\s*\*\*`(?P<ids>[^`]+)`\s*`(?P<exec>[^`]+)`\*\*\s*(?P<desc>.+)$"
)
SINGLE_ID_RE = re.compile(r"^PH-(\d{4})([A-Z]?)$")
RANGE_ID_RE = re.compile(r"^PH-(\d{4})`\s*[–-]\s*`PH-(\d{4})$")
VALID_EXEC_PREFIXES = ("AGENT", "HUMAN", "HYBRID")


def _parse_phase_ids(ids_text: str) -> tuple[list[tuple[int, str]], str | None]:
    """Parse single phase ID or range expression inside backticks."""
    text = ids_text.strip()
    m_single = SINGLE_ID_RE.match(text)
    if m_single:
        return [(int(m_single.group(1)), m_single.group(2))], None

    # Support ranges written as `PH-0043` – `PH-0050` inside one line
    parts = [p.strip() for p in re.split(r"`\s*[–-]\s*`", text)]
    if len(parts) == 2:
        a = SINGLE_ID_RE.match(parts[0])
        b = SINGLE_ID_RE.match(parts[1])
        if a and b:
            start_n, end_n = int(a.group(1)), int(b.group(1))
            if end_n < start_n:
                return [], f"invalid descending phase range: {text}"
            return [(n, "") for n in range(start_n, end_n + 1)], None

    return [], f"unrecognized phase ID token: `{text}`"


def audit_roadmap(root: Path) -> dict:
    """Validate phase files under docs/roadmap/phases and compute deterministic progress."""
    phases_dir = root / "docs" / "roadmap" / "phases"
    readme_path = root / "docs" / "roadmap" / "README.md"
    errors: list[str] = []
    warnings: list[str] = []

    if not phases_dir.is_dir():
        return {"errors": ["missing docs/roadmap/phases directory"], "warnings": [], "summary": {}}

    phase_files = sorted(
        p for p in phases_dir.glob("*.md") if not p.name.startswith("_")
    )
    if not phase_files:
        return {"errors": ["no phase markdown files found in docs/roadmap/phases"], "warnings": [], "summary": {}}

    readme_text = readme_path.read_text(encoding="utf-8", errors="replace") if readme_path.is_file() else ""
    seen_ids: dict[str, str] = {}
    total_items = 0
    done_items = 0
    expanded_phases = 0

    for pf in phase_files:
        rel = pf.relative_to(root).as_posix()
        if readme_text and pf.name not in readme_text:
            warnings.append(f"{rel}: phase file not referenced in docs/roadmap/README.md")

        prev_num = -1
        for lineno, line in enumerate(pf.read_text(encoding="utf-8", errors="replace").splitlines(), 1):
            if line.lstrip().startswith("- [") and "PH-" in line:
                m = PHASE_LINE_RE.match(line)
                if not m:
                    # Handle ranges separated cleanly like **`PH-0043` – `PH-0050` `[AGENT / HYBRID]`**
                    m_alt = re.match(
                        r"^\s*-\s*\[(?P<state>[ xX])\]\s*\*\*`(?P<p1>PH-\d{4})`\s*[–-]\s*`(?P<p2>PH-\d{4})`\s*`(?P<exec>[^`]+)`\*\*\s*(?P<desc>.+)$",
                        line,
                    )
                    if not m_alt:
                        errors.append(f"{rel}:{lineno}: malformed roadmap item syntax -> {line.strip()[:80]}")
                        continue
                    state = m_alt.group("state")
                    ids_expr = f"{m_alt.group('p1')}` – `{m_alt.group('p2')}"
                    exec_tag = m_alt.group("exec").strip().strip("[]")
                else:
                    state = m.group("state")
                    ids_expr = m.group("ids")
                    exec_tag = m.group("exec").strip().strip("[]")

                if not any(exec_tag.startswith(p) for p in VALID_EXEC_PREFIXES):
                    errors.append(f"{rel}:{lineno}: invalid executor tag `[{exec_tag}]` (expected AGENT/HUMAN/HYBRID)")

                parsed_ids, err = _parse_phase_ids(ids_expr)
                if err:
                    errors.append(f"{rel}:{lineno}: {err}")
                    continue

                total_items += 1
                if state.lower() == "x":
                    done_items += 1

                for num, suffix in parsed_ids:
                    code = f"PH-{num:04d}{suffix}"
                    if code in seen_ids:
                        errors.append(f"{rel}:{lineno}: duplicate phase ID {code} (already in {seen_ids[code]})")
                    else:
                        seen_ids[code] = f"{rel}:{lineno}"
                    if num < prev_num:
                        errors.append(f"{rel}:{lineno}: out-of-order phase {code} after PH-{prev_num:04d}")
                    prev_num = num
                    expanded_phases += 1

    return {
        "files_checked": len(phase_files),
        "total_checklist_items": total_items,
        "done_checklist_items": done_items,
        "expanded_phase_count": expanded_phases,
        "errors": errors,
        "warnings": warnings,
    }
