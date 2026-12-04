#!/usr/bin/env python3
"""External watchers: SP2KP API contract probe and BPK regulation watchlist.

Needs the network, so it is NOT a pre-commit guard (a flaky network must never block a commit).
Parsing and judging logic is pure and unit-tested offline; only `fetch` touches the network.
Run on demand or from the scheduled workflow.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import urllib.error
import urllib.parse
import urllib.request
from datetime import date, timedelta
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPT_DIR))

CONFIG_REL = "docs/references/00-index/external-watch.json"
USER_AGENT = "Mozilla/5.0 (sistem-insight-nasional external-watch)"


def find_repo_root(start: Path | None = None) -> Path:
    cur = (start or Path.cwd()).resolve()
    for candidate in [cur, *cur.parents]:
        if (candidate / ".git").exists() and (candidate / "package.json").is_file():
            return candidate
    return Path.cwd().resolve()


def render_path(path: str, today: date) -> str:
    """Replace {today} and {today-Nd} placeholders with ISO dates."""

    def repl(match: re.Match) -> str:
        days = int(match.group(1) or 0)
        return (today - timedelta(days=days)).isoformat()

    return re.sub(r"\{today(?:-(\d+)d)?\}", repl, path)


def rows_of(payload: object) -> list[dict]:
    """Unwrap the SP2KP envelope into a list of row dicts (empty when the shape is a single object)."""
    data = payload.get("data", payload) if isinstance(payload, dict) else payload
    if isinstance(data, dict) and isinstance(data.get("data"), list):
        data = data["data"]
    return [r for r in data if isinstance(r, dict)] if isinstance(data, list) else []


def check_endpoint(spec: dict, status: int, body: bytes, pii_keys: list[str]) -> list[dict]:
    """Judge one SP2KP response against its contract. Returns findings (empty list means healthy)."""
    findings: list[dict] = []

    def add(kind: str, detail: str) -> None:
        findings.append({"endpoint": spec["id"], "kind": kind, "detail": detail})

    if status != spec["expect_status"]:
        if spec["expect_status"] == 401 and status == 200:
            add("access-opened", "endpoint yang seharusnya terproteksi kini terbuka (tinjau pemanfaatan dan privasi)")
        elif spec["expect_status"] == 200 and status == 401:
            add("access-closed", "endpoint yang tadinya publik kini meminta token")
        else:
            add("status", f"expected {spec['expect_status']}, got {status}")
        return findings
    if status != 200:
        return findings
    try:
        payload = json.loads(body.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError):
        add("not-json", "response is not valid JSON")
        return findings
    rows = rows_of(payload)
    if spec.get("row_keys"):
        if not rows:
            add("no-rows", "no data rows returned to check keys against")
        else:
            missing = [k for k in spec["row_keys"] if k not in rows[0]]
            if missing:
                add("schema-drift", f"missing keys: {missing}")
    needle = spec.get("must_contain")
    if needle and not any(all(r.get(k) == v for k, v in needle.items()) for r in rows):
        add("record-missing", f"no row matching {needle}")
    leaked = sorted({k for r in rows for k in pii_keys if k in r})
    if leaked:
        add("pii-fields-present", f"keys that can carry staff identity: {leaked} (ingest must strip them)")
    return findings


def parse_bpk_slugs(html: str) -> list[str]:
    """Extract unique /Details/<id>/<slug> paths from a BPK search page."""
    return sorted(set(re.findall(r'href="(/Details/\d+/[^"#?]+)"', html)))


def check_regulation(item: dict, html: str) -> dict:
    slugs = [s for s in parse_bpk_slugs(html) if re.search(item["slug_regex"], s)]
    state = "present" if slugs else "absent"
    return {
        "id": item["id"],
        "state": state,
        "expected": item["expected"],
        "changed": state != item["expected"],
        "matches": [f"https://peraturan.bpk.go.id{s}" for s in slugs],
        "why": item.get("why", ""),
    }


def fetch(url: str, timeout: int = 25) -> tuple[int, bytes]:
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT, "Accept": "application/json, text/html"})
    try:
        with urllib.request.urlopen(request, timeout=timeout) as resp:
            return resp.status, resp.read()
    except urllib.error.HTTPError as exc:
        return exc.code, exc.read()


def run(root: Path, today: date, only: str | None) -> dict:
    config = json.loads((root / CONFIG_REL).read_text(encoding="utf-8"))
    report: dict = {"today": today.isoformat(), "sp2kp": [], "regulations": [], "errors": []}
    if only in (None, "sp2kp"):
        base = config["sp2kp"]["base_url"]
        for spec in config["sp2kp"]["endpoints"]:
            try:
                status, body = fetch(base + render_path(spec["path"], today))
            except (urllib.error.URLError, TimeoutError, OSError) as exc:
                report["errors"].append({"endpoint": spec["id"], "detail": f"network error: {exc}"})
                continue
            report["sp2kp"] += check_endpoint(spec, status, body, config["sp2kp"]["pii_keys"])
    if only in (None, "regulations"):
        for item in config["regulations"]["watchlist"]:
            url = config["regulations"]["search_url"].format(keywords=urllib.parse.quote_plus(item["keywords"]))
            try:
                _, body = fetch(url)
            except (urllib.error.URLError, TimeoutError, OSError) as exc:
                report["errors"].append({"endpoint": item["id"], "detail": f"network error: {exc}"})
                continue
            report["regulations"].append(check_regulation(item, body.decode("utf-8", "ignore")))
    return report


def needs_attention(report: dict) -> bool:
    contract = any(f["kind"] != "pii-fields-present" for f in report["sp2kp"])
    return contract or any(r["changed"] for r in report["regulations"]) or bool(report["errors"])


def main() -> int:
    parser = argparse.ArgumentParser(description="SP2KP contract probe and regulation watchlist (network).")
    parser.add_argument("--root", type=Path, default=None)
    parser.add_argument("--today", default=None, help="ISO date for {today} placeholders. Defaults to the system date.")
    parser.add_argument("--only", choices=["sp2kp", "regulations"], default=None)
    parser.add_argument("--fail-on-change", action="store_true")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    root = args.root.resolve() if args.root else find_repo_root()
    today = date.fromisoformat(args.today) if args.today else date.today()
    report = run(root, today, args.only)
    if args.json:
        print(json.dumps(report, ensure_ascii=False, indent=2))
    else:
        print(f"External watch @ {report['today']}")
        for f in report["sp2kp"]:
            print(f"  SP2KP  {f['kind']:<20} {f['endpoint']}: {f['detail']}")
        for r in report["regulations"]:
            flag = "CHANGED" if r["changed"] else "unchanged"
            print(f"  REG    {r['state']:<8} {flag:<9} {r['id']} {' '.join(r['matches'])}")
        for e in report["errors"]:
            print(f"  ERROR  {e['endpoint']}: {e['detail']}")
    return 1 if (args.fail_on_change and needs_attention(report)) else 0


if __name__ == "__main__":
    raise SystemExit(main())
