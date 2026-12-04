#!/usr/bin/env python3
"""List upcoming deadlines from kalender-tenggat.json for an explicit date. Clock-dependent by design.

This is intentionally NOT a pre-commit guard: its output changes with the date you pass,
so it must never block a commit. It is for people, agents, and scheduled reports.
"""

from __future__ import annotations

import argparse
import json
import sys
from datetime import date, timedelta
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPT_DIR))

from lib.calendar_core import load_calendar, occurrences


def find_repo_root(start: Path | None = None) -> Path:
    cur = (start or Path.cwd()).resolve()
    for candidate in [cur, *cur.parents]:
        if (candidate / ".git").exists() and (candidate / "package.json").is_file():
            return candidate
    return Path.cwd().resolve()


def upcoming(data: dict, today: date, days: int, include_routine: bool = False, category: str | None = None) -> list[dict]:
    """Return occurrences within [today, today+days], each with t_minus (days remaining)."""
    end = today + timedelta(days=days)
    rows: list[dict] = []
    for event in data["events"]:
        if category and event["category"] != category:
            continue
        routine = event["kind"] == "recurring" and event["rule"]["freq"] in ("daily", "weekly")
        if routine and not include_routine:
            continue
        for d in occurrences(event, today, end):
            rows.append(
                {
                    "date": d.isoformat(),
                    "t_minus": (d - today).days,
                    "id": event["id"],
                    "title": event["title"],
                    "verification": event["verification"],
                    "owners": event.get("owners", []),
                    "roadmap": event.get("roadmap", []),
                }
            )
    return sorted(rows, key=lambda r: (r["date"], r["id"]))


def stale(data: dict, today: date, stale_days: int) -> list[dict]:
    """Events resting on unverified evidence whose last check is older than stale_days."""
    out: list[dict] = []
    for event in data["events"]:
        if event["verification"] not in ("hipotesis", "sumber-web-sekunder"):
            continue
        checked = date.fromisoformat(event.get("retrieved") or data["last_verified"])
        age = (today - checked).days
        if age > stale_days:
            out.append({"id": event["id"], "verification": event["verification"], "age_days": age})
    return out


def main() -> int:
    parser = argparse.ArgumentParser(description="Upcoming deadlines (clock-dependent, never a commit gate).")
    parser.add_argument("--root", type=Path, default=None)
    parser.add_argument("--today", default=None, help="ISO date. Defaults to the system date.")
    parser.add_argument("--days", type=int, default=45)
    parser.add_argument("--category", default=None)
    parser.add_argument("--include-routine", action="store_true", help="Also list daily and weekly events")
    parser.add_argument("--stale-days", type=int, default=180)
    parser.add_argument("--fail-on-stale", action="store_true")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()

    root = args.root.resolve() if args.root else find_repo_root()
    today = date.fromisoformat(args.today) if args.today else date.today()
    data = load_calendar(root)
    rows = upcoming(data, today, args.days, args.include_routine, args.category)
    old = stale(data, today, args.stale_days)

    if args.json:
        print(json.dumps({"today": today.isoformat(), "days": args.days, "upcoming": rows, "stale": old}, ensure_ascii=False, indent=2))
    else:
        print(f"Tenggat dalam {args.days} hari sejak {today.isoformat()} ({len(rows)} item)")
        for r in rows:
            print(f"  T-{r['t_minus']:>3}  {r['date']}  [{r['verification']}] {r['id']}: {r['title']}")
        print(f"Bukti tidak resmi lebih tua dari {args.stale_days} hari: {len(old)}")
        for s in old:
            print(f"  STALE {s['id']} ({s['verification']}, {s['age_days']} hari)")
    return 1 if (old and args.fail_on_stale) else 0


if __name__ == "__main__":
    raise SystemExit(main())
