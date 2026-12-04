"""Verify evidence in data files: every entry that claims an archived source must quote it verbatim."""

from __future__ import annotations

import json
from pathlib import Path

from .calendar_core import EVIDENCE_REQUIRED, VERIFICATIONS, verify_snippet

ASSERTIONS_REL = "docs/references/00-index/fact-assertions.json"


def audit_evidence_files(root: Path) -> dict:
    """Check every `entries[]` item of the JSON files listed under `evidence_json` in fact-assertions.json."""
    config_path = root / ASSERTIONS_REL
    if not config_path.is_file():
        return {"errors": [], "warnings": [], "entries_checked": 0}
    try:
        files = json.loads(config_path.read_text(encoding="utf-8")).get("evidence_json", [])
    except json.JSONDecodeError:
        return {"errors": [], "warnings": [], "entries_checked": 0}
    errors: list[str] = []
    cache: dict[str, str] = {}
    checked = 0
    for rel in files:
        path = root / rel
        if not path.is_file():
            errors.append(f"evidence_json file missing: {rel}")
            continue
        try:
            entries = json.loads(path.read_text(encoding="utf-8")).get("entries", [])
        except json.JSONDecodeError as exc:
            errors.append(f"{rel}: invalid JSON -> {exc}")
            continue
        seen: set[str] = set()
        for entry in entries:
            checked += 1
            eid = entry.get("id", "<no-id>")
            label = f"{rel}:{eid}"
            if eid in seen:
                errors.append(f"{label}: duplicate id")
            seen.add(eid)
            verification = entry.get("verification")
            if verification not in VERIFICATIONS:
                errors.append(f"{label}: unknown verification {verification!r}")
                continue
            if verification in EVIDENCE_REQUIRED:
                if "evidence" not in entry:
                    errors.append(f"{label}: verification `{verification}` requires evidence")
                else:
                    problem = verify_snippet(root, entry["evidence"], cache)
                    if problem:
                        errors.append(f"{label}: {problem}")
            elif verification == "sumber-web-sekunder" and not (entry.get("source_note") and entry.get("retrieved")):
                errors.append(f"{label}: secondary entries need source_note and retrieved date")
    return {"errors": errors, "warnings": [], "entries_checked": checked}
