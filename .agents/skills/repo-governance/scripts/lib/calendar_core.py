"""Deterministic core for the deadline calendar: loading, rule expansion, and evidence checks.

Nothing here reads the clock or the network. Callers pass explicit dates.
"""

from __future__ import annotations

import calendar
import json
import re
from datetime import date, timedelta
from pathlib import Path

CALENDAR_REL = "docs/references/00-index/kalender-tenggat.json"
CALENDAR_MD_REL = "docs/references/00-index/kalender-tenggat.md"
RPJMD_REL = "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/rpjmd-2025-2029-target-indikator-kem-ppkf.md"

CATEGORIES = {
    "siklus-daerah",
    "rpjmd-target",
    "rilis-statistik",
    "tpid-harga",
    "pembinaan-statistik",
    "sdi-tata-kelola",
    "hukum-horizon",
}
KINDS = {"recurring", "one-off", "target", "pending", "relative"}
VERIFICATIONS = {"teks-diarsipkan", "dokumen-lokal", "sumber-web-sekunder", "hipotesis"}
EVIDENCE_REQUIRED = {"teks-diarsipkan", "dokumen-lokal"}
FREQS = {"yearly", "monthly", "weekly", "daily", "min_per_year"}
WEEKDAYS = {"Mon": 0, "Tue": 1, "Wed": 2, "Thu": 3, "Fri": 4, "Sat": 5, "Sun": 6}


def normalize(text: str) -> str:
    """Collapse whitespace so PDF line breaks do not affect snippet matching."""
    return re.sub(r"\s+", " ", text)


def load_calendar(root: Path) -> dict:
    return json.loads((root / CALENDAR_REL).read_text(encoding="utf-8"))


def week_window(year: int, month: int, week: int) -> tuple[date, date]:
    """Convention: week N of a month spans days 7(N-1)+1 .. 7N, capped at month end."""
    last = calendar.monthrange(year, month)[1]
    return date(year, month, min(7 * (week - 1) + 1, last)), date(year, month, min(7 * week, last))


def _yearly_dates(rule: dict, year: int) -> list[date]:
    months = rule.get("months") or [rule["month"]]
    out: list[date] = []
    for month in months:
        last = calendar.monthrange(year, month)[1]
        if "week" in rule:
            out.append(week_window(year, month, rule["week"])[1])
        elif rule.get("end_of_month"):
            out.append(date(year, month, last))
        else:
            out.append(date(year, month, min(rule["day"], last)))
    return out


def occurrences(event: dict, start: date, end: date) -> list[date]:
    """Expand an event into concrete deadline dates inside [start, end]. Pure and clock-free."""
    kind = event["kind"]
    if kind == "one-off":
        d = date.fromisoformat(event["date"])
        return [d] if start <= d <= end else []
    if kind == "target":
        d = date.fromisoformat(event["date"]) if "date" in event else date(event["year"], 12, 31)
        return [d] if start <= d <= end else []
    if kind != "recurring":
        return []
    rule = event["rule"]
    freq = rule["freq"]
    if freq == "min_per_year":
        return []
    years = event.get("years")
    if freq == "yearly":
        found = [d for y in range(start.year, end.year + 1) if not years or y in years for d in _yearly_dates(rule, y)]
        return sorted(d for d in found if start <= d <= end)
    out: list[date] = []
    cur = start
    while cur <= end:
        if freq == "daily" and (not rule.get("working_days") or cur.weekday() < 5):
            out.append(cur)
        elif freq == "weekly" and cur.weekday() in {WEEKDAYS[w] for w in (rule.get("weekdays") or [rule["weekday"]])}:
            out.append(cur)
        elif freq == "monthly" and cur.day == min(rule["day"], calendar.monthrange(cur.year, cur.month)[1]):
            out.append(cur)
        cur += timedelta(days=1)
    return out


def verify_snippet(root: Path, evidence: dict, cache: dict[str, str]) -> str | None:
    """Return an error string if the evidence snippet is not found in the cited file, else None."""
    rel = evidence.get("file", "")
    path = root / rel
    if not path.is_file():
        return f"evidence file missing: {rel}"
    if rel not in cache:
        cache[rel] = normalize(path.read_text(encoding="utf-8", errors="replace"))
    snippet = normalize(evidence.get("snippet", "")).strip()
    if not snippet:
        return f"empty evidence snippet for {rel}"
    if snippet not in cache[rel]:
        return f"snippet not found in {rel}: {snippet[:70]!r}"
    return None


def parse_rpjmd_targets(root: Path) -> list[dict]:
    """Parse the RPJMD target tables into [{indikator, targets:{year:value}, pengampu}] deterministically."""
    path = root / RPJMD_REL
    if not path.is_file():
        return []
    rows: list[dict] = []
    years: list[str] = []
    for line in path.read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) >= 9 and cells[1] == "Indikator":
            years = cells[2:8]
            continue
        if years and len(cells) >= 9 and line.startswith("|") and not set(line) <= set("|:- "):
            rows.append(
                {
                    "indikator": cells[1],
                    "targets": dict(zip(years, cells[2:8])),
                    "pengampu": cells[8],
                }
            )
    return rows
