"""Derived-fact consistency: numbers quoted in docs must match values computed from source files.

Facts are computed from the CALM model and repository files. The assertions (which doc claims which fact)
live in docs/references/00-index/fact-assertions.json so project-specific claims stay inside the repo.
"""

from __future__ import annotations

import json
import re
from pathlib import Path

from .calendar_core import parse_rpjmd_targets

CALM_REL = "architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json"
ASSERTIONS_REL = "docs/references/00-index/fact-assertions.json"
EA_DOC_REL = "docs/architecture/01-enterprise-architecture-principles.md"
RISK_DOC_REL = "docs/architecture/02-high-level-risks-and-mitigations.md"
SVG_DIR_REL = "docs/architecture/as-is-generated"
CALENDAR_REL = "docs/references/00-index/kalender-tenggat.json"
PETA_REL = "docs/references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/peta-kegiatan-rutin-tunggangan.md"
DOSSIER_DIR_REL = "docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator"
GUARD_REGISTRY_REL = "docs/architecture/guard-registry.json"
SLICES_DIR_REL = "src/features"
HETHAP_REL = "docs/references/05-standar-teknis-interoperabilitas/het-hap-acuan.json"


def compute_facts(root: Path) -> dict[str, int]:
    facts: dict[str, int] = {}
    calm = root / CALM_REL
    if calm.is_file():
        try:  # a malformed model is reported by the CALM audit, so just skip its facts
            data = json.loads(calm.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            data = {}
        types = [n.get("node-type") for n in data.get("nodes", [])]
        if data:
            facts["calm.actors"] = types.count("actor")
            facts["calm.assets"] = len(types) - types.count("actor") - types.count("ecosystem")
            facts["calm.controls"] = len(data.get("controls", {}))
            facts["calm.relationships"] = len(data.get("relationships", []))
            facts["calm.flows"] = len(data.get("flows", []))
    svg_dir = root / SVG_DIR_REL
    if svg_dir.is_dir():
        # Only exported diagrams count. static/img holds a copied icon, not a diagram.
        facts["calm.svgs"] = sum(1 for p in svg_dir.rglob("*.svg") if "_diagrams" in p.parts)
    cal = root / CALENDAR_REL
    if cal.is_file():
        try:
            facts["calendar.events"] = len(json.loads(cal.read_text(encoding="utf-8")).get("events", []))
        except json.JSONDecodeError:
            pass
    peta = root / PETA_REL
    if peta.is_file():
        facts["peta.rows"] = len(re.findall(r"^\| \d+ \|", peta.read_text(encoding="utf-8"), re.M))
    hh = root / HETHAP_REL
    if hh.is_file():
        try:
            entries = json.loads(hh.read_text(encoding="utf-8")).get("entries", [])
            facts["hethap.verified"] = sum(1 for e in entries if e.get("verification") == "teks-diarsipkan")
            facts["hethap.secondary"] = sum(1 for e in entries if e.get("verification") != "teks-diarsipkan")
        except json.JSONDecodeError:
            pass
    rows = parse_rpjmd_targets(root)
    if rows:
        facts["rpjmd.indicators"] = len(rows)
        facts["rpjmd.bps_pengampu"] = sum(1 for r in rows if re.search(r"\bBPS\b", r["pengampu"]))
    dossier_dir = root / DOSSIER_DIR_REL
    if dossier_dir.is_dir():
        facts["dossier.files"] = sum(1 for p in dossier_dir.glob("*.md") if re.match(r"^\d{2}-", p.name))
    registry = root / GUARD_REGISTRY_REL
    if registry.is_file():
        try:
            facts["guards.count"] = len(json.loads(registry.read_text(encoding="utf-8")).get("guards", []))
        except json.JSONDecodeError:
            pass
    slices = root / SLICES_DIR_REL
    if slices.is_dir():
        facts["slices.count"] = sum(1 for p in slices.iterdir() if p.is_dir())
    ea = root / EA_DOC_REL
    if ea.is_file():
        facts["docs.ea_principles"] = len(re.findall(r"^### `EA-\d+`", ea.read_text(encoding="utf-8"), re.M))
    risk = root / RISK_DOC_REL
    if risk.is_file():
        nums = [int(n) for n in re.findall(r"^\| `RISK-(\d+)`", risk.read_text(encoding="utf-8"), re.M)]
        facts["docs.risks"] = len(nums)
        facts["docs.risk_max"] = max(nums) if nums else 0
    return facts


def audit_facts(root: Path) -> dict:
    errors: list[str] = []
    path = root / ASSERTIONS_REL
    if not path.is_file():
        return {"errors": [], "warnings": [f"missing {ASSERTIONS_REL}; no derived-fact assertions enforced"], "assertions_checked": 0}
    try:
        config = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        return {"errors": [f"{ASSERTIONS_REL}: invalid JSON -> {exc}"], "warnings": [], "assertions_checked": 0}
    facts = compute_facts(root)
    checked = 0
    for item in config.get("assertions", []):
        label = f"{item['file']} ~ /{item['pattern']}/ => {item['fact']}"
        if item["fact"] not in facts:
            errors.append(f"unknown fact `{item['fact']}` ({label})")
            continue
        doc = root / item["file"]
        if not doc.is_file():
            errors.append(f"assertion file missing: {item['file']}")
            continue
        matches = re.findall(item["pattern"], doc.read_text(encoding="utf-8"))
        if not matches:
            errors.append(f"claim not found (remove or fix assertion): {label}")
            continue
        for found in matches:
            checked += 1
            value = int(found if isinstance(found, str) else found[0])
            if value != facts[item["fact"]]:
                errors.append(f"stale number in {item['file']}: states {value}, actual {item['fact']}={facts[item['fact']]}")
    return {"errors": errors, "warnings": [], "assertions_checked": checked, "facts": facts}
