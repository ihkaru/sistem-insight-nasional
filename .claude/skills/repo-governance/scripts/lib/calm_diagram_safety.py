"""Lint CALM text that is rendered into Mermaid diagrams (fast, offline, no browser).

`calm docify --export-diagrams svg` is the authoritative check but needs a browser (~15s), so it runs in CI.
This lint catches characters and syntax patterns that break Mermaid rendering across ALL CALM models at commit time.
"""

from __future__ import annotations

import json
from pathlib import Path

NODE_NAME_FORBIDDEN = ",;#:+"  # commas/colons/hashes/semicolons/+ break Mermaid sequence & flowchart parsing
MESSAGE_FORBIDDEN = ";#"  # ';' ends a Mermaid statement, '#' starts an entity


def audit_calm_diagram_safety(root: Path) -> dict:
    errors: list[str] = []
    arch_dir = root / "architecture"
    if not arch_dir.is_dir():
        return {"errors": [], "warnings": [], "items_checked": 0}

    checked = 0
    for path in sorted(arch_dir.rglob("*.architecture.json")):
        rel = path.relative_to(root).as_posix()
        try:  # a malformed model is reported by the CALM audit
            data = json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            continue
        for node in data.get("nodes", []):
            checked += 1
            name = node.get("name", "")
            for ch in NODE_NAME_FORBIDDEN:
                if ch in name:
                    errors.append(f"{rel}: node {node['unique-id']}: name contains {ch!r} (breaks Mermaid participant names)")
            if name and name[0].isdigit():
                errors.append(f"{rel}: node {node['unique-id']}: name starts with digit {name[0]!r} (breaks Mermaid sequenceDiagram)")
        for rel_item in data.get("relationships", []):
            checked += 1
            for ch in MESSAGE_FORBIDDEN:
                if ch in rel_item.get("description", ""):
                    errors.append(f"{rel}: relationship {rel_item['unique-id']}: description contains {ch!r}")
        for flow in data.get("flows", []):
            for tr in flow.get("transitions", []):
                checked += 1
                for ch in MESSAGE_FORBIDDEN:
                    if ch in tr.get("description", ""):
                        errors.append(f"{rel}: flow {flow['unique-id']} step {tr.get('sequence-number')}: description contains {ch!r}")
    return {"errors": errors, "warnings": [], "items_checked": checked}
