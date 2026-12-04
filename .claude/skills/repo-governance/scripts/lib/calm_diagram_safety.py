"""Lint CALM text that is rendered into Mermaid diagrams (fast, offline, no browser).

`calm docify --export-diagrams svg` is the authoritative check but needs a browser (~15s), so it runs in CI.
This lint catches the characters that have actually broken diagram parsing, at commit time.
"""

from __future__ import annotations

import json
from pathlib import Path

CALM_REL = "architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json"
NODE_NAME_FORBIDDEN = ",;#:"  # a comma in a participant name caused a Mermaid parse error
MESSAGE_FORBIDDEN = ";#"  # ';' ends a Mermaid statement, '#' starts an entity


def audit_calm_diagram_safety(root: Path) -> dict:
    errors: list[str] = []
    path = root / CALM_REL
    if not path.is_file():
        return {"errors": [], "warnings": [], "items_checked": 0}
    try:  # a malformed model is reported by the CALM audit
        data = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError:
        return {"errors": [], "warnings": [], "items_checked": 0}
    checked = 0
    for node in data.get("nodes", []):
        checked += 1
        for ch in NODE_NAME_FORBIDDEN:
            if ch in node.get("name", ""):
                errors.append(f"node {node['unique-id']}: name contains {ch!r} (breaks Mermaid participant names)")
    for rel in data.get("relationships", []):
        checked += 1
        for ch in MESSAGE_FORBIDDEN:
            if ch in rel.get("description", ""):
                errors.append(f"relationship {rel['unique-id']}: description contains {ch!r}")
    for flow in data.get("flows", []):
        for tr in flow.get("transitions", []):
            checked += 1
            for ch in MESSAGE_FORBIDDEN:
                if ch in tr.get("description", ""):
                    errors.append(f"flow {flow['unique-id']} step {tr.get('sequence-number')}: description contains {ch!r}")
    return {"errors": errors, "warnings": [], "items_checked": checked}
