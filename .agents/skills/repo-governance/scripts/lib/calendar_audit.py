"""Pre-commit grade audit of the deadline calendar: structure, evidence, references, and freshness."""

from __future__ import annotations

import json
import re
from datetime import date
from pathlib import Path

from .calendar_core import (
    CALENDAR_MD_REL,
    CALENDAR_REL,
    CATEGORIES,
    EVIDENCE_REQUIRED,
    FREQS,
    KINDS,
    VERIFICATIONS,
    WEEKDAYS,
    load_calendar,
    parse_rpjmd_targets,
    verify_snippet,
)
from .calendar_render import render_markdown

PH_RE = re.compile(r"PH-\d{4}[A-Z]?")
REGISTRY_REL = "docs/references/00-index/actor-registry.json"


def _is_iso(value: object) -> bool:
    try:
        date.fromisoformat(str(value))
        return True
    except ValueError:
        return False


def _roadmap_ids(root: Path) -> set[str]:
    ids: set[str] = set()
    for pf in (root / "docs" / "roadmap" / "phases").glob("*.md"):
        ids.update(PH_RE.findall(pf.read_text(encoding="utf-8", errors="replace")))
    return ids


def _check_rule(eid: str, event: dict, errors: list[str]) -> None:
    kind = event["kind"]
    rule = event.get("rule")
    if kind == "recurring":
        if not isinstance(rule, dict) or rule.get("freq") not in FREQS:
            errors.append(f"{eid}: recurring needs rule.freq in {sorted(FREQS)}")
            return
        freq = rule["freq"]
        if freq == "yearly":
            if not (1 <= rule.get("month", 0) <= 12) or not any(k in rule for k in ("week", "day", "end_of_month")):
                errors.append(f"{eid}: yearly rule needs month (1-12) and one of week/day/end_of_month")
            if "week" in rule and not 1 <= rule["week"] <= 5:
                errors.append(f"{eid}: rule.week must be 1-5")
        elif freq == "monthly" and not 1 <= rule.get("day", 0) <= 31:
            errors.append(f"{eid}: monthly rule needs day 1-31")
        elif freq == "weekly":
            days = rule.get("weekdays") or ([rule["weekday"]] if "weekday" in rule else [])
            if not days or any(d not in WEEKDAYS for d in days):
                errors.append(f"{eid}: weekly rule needs weekday(s) in {sorted(WEEKDAYS)}")
        elif freq == "min_per_year" and not isinstance(rule.get("count"), int):
            errors.append(f"{eid}: min_per_year rule needs integer count")
    elif kind == "one-off" and not _is_iso(event.get("date")):
        errors.append(f"{eid}: one-off needs ISO date")
    elif kind == "target":
        if "date" in event and not _is_iso(event["date"]):
            errors.append(f"{eid}: target date must be ISO")
        if "date" not in event and not isinstance(event.get("year"), int):
            errors.append(f"{eid}: target needs date or integer year")
    elif kind == "relative" and not (isinstance(rule, dict) and rule.get("description")):
        errors.append(f"{eid}: relative needs rule.description")


def audit_calendar(root: Path) -> dict:
    errors: list[str] = []
    warnings: list[str] = []
    path = root / CALENDAR_REL
    if not path.is_file():
        return {"errors": [f"missing {CALENDAR_REL}"], "warnings": [], "events_checked": 0}
    try:
        data = load_calendar(root)
    except json.JSONDecodeError as exc:
        return {"errors": [f"{CALENDAR_REL}: invalid JSON -> {exc}"], "warnings": [], "events_checked": 0}

    if not _is_iso(data.get("last_verified")):
        errors.append("last_verified must be an ISO date")
    for key in ("week_convention", "verification_levels", "events"):
        if key not in data:
            errors.append(f"missing top-level key `{key}`")
    events = data.get("events", [])

    registry_path = root / REGISTRY_REL
    entity_ids: set[str] = set()
    if registry_path.is_file():
        try:  # a malformed registry is reported by the references audit, not here
            entity_ids = {a["entity_id"] for a in json.loads(registry_path.read_text(encoding="utf-8")).get("actors", [])}
        except (json.JSONDecodeError, KeyError, TypeError):
            entity_ids = set()
    roadmap_ids = _roadmap_ids(root)
    rpjmd_count = len(parse_rpjmd_targets(root))
    cache: dict[str, str] = {}
    seen: set[str] = set()

    for event in events:
        eid = event.get("id", "<no-id>")
        if eid in seen:
            errors.append(f"{eid}: duplicate id")
        seen.add(eid)
        for key in ("id", "title", "category", "kind", "verification", "owners", "roadmap"):
            if key not in event:
                errors.append(f"{eid}: missing field `{key}`")
        if event.get("category") not in CATEGORIES:
            errors.append(f"{eid}: unknown category {event.get('category')!r}")
        if event.get("kind") not in KINDS:
            errors.append(f"{eid}: unknown kind {event.get('kind')!r}")
            continue
        if event.get("verification") not in VERIFICATIONS:
            errors.append(f"{eid}: unknown verification {event.get('verification')!r}")
            continue
        _check_rule(eid, event, errors)

        verification = event["verification"]
        if verification in EVIDENCE_REQUIRED:
            if "evidence" not in event:
                errors.append(f"{eid}: verification `{verification}` requires evidence {{file, snippet}}")
            else:
                problem = verify_snippet(root, event["evidence"], cache)
                if problem:
                    errors.append(f"{eid}: {problem}")
        if verification == "sumber-web-sekunder":
            if not str(event.get("source_url", "")).startswith("https://"):
                errors.append(f"{eid}: sumber-web-sekunder requires https source_url")
            if not _is_iso(event.get("retrieved")):
                errors.append(f"{eid}: sumber-web-sekunder requires ISO `retrieved` date")
        for owner in event.get("owners", []):
            if entity_ids and owner not in entity_ids:
                errors.append(f"{eid}: owner `{owner}` not in actor-registry.json")
        for ph in event.get("roadmap", []):
            if ph not in roadmap_ids:
                errors.append(f"{eid}: roadmap ref {ph} not found in docs/roadmap/phases")
        if "indicator_count" in event and rpjmd_count and event["indicator_count"] != rpjmd_count:
            errors.append(f"{eid}: indicator_count {event['indicator_count']} != {rpjmd_count} rows parsed from RPJMD table")

    md_path = root / CALENDAR_MD_REL
    if not errors:
        expected = render_markdown(root, data)
        if not md_path.is_file():
            errors.append(f"missing {CALENDAR_MD_REL}; run `bun run calendar:build`")
        elif md_path.read_text(encoding="utf-8") != expected:
            errors.append(f"{CALENDAR_MD_REL} is stale vs {CALENDAR_REL}; run `bun run calendar:build`")
    return {"errors": errors, "warnings": warnings, "events_checked": len(events)}
