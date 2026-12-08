"""Deterministic PostgreSQL-First Analytics auditor (`INV-PG-FIRST`).

Enforces three non-negotiable invariants across the repository:
1. Repository `GEMINI.md` must codify the `INV-PG-FIRST` PostgreSQL-First Analytics rule.
2. Every analytical web & API handler in `crates/sin-server/src/http/handlers/{web,api}.rs`
   (`welfare`, `growth_quality`, `policy_brief`, `policy_deck`) must invoke its `*_live`
   PostgreSQL loader with `runtime.store()` instead of static-only JSON loaders.
3. Svelte UI pages & components (`crates/sin-server/resources/js/{pages,components}/**/*.svelte`)
   must never hardcode analytical numeric series arrays (`values: [n1, n2, n3, n4...]`).
"""

from __future__ import annotations

import re
from pathlib import Path

REQUIRED_LIVE_HANDLERS = {
    "crates/sin-server/src/http/handlers/web.rs": [
        ("pub async fn growth_quality", "load_growth_quality_report_live"),
        ("pub async fn welfare", "load_welfare_dashboard_report_live"),
        ("pub async fn policy_brief", "load_policy_brief_report_live"),
        ("pub async fn policy_deck", "load_policy_brief_report_live"),
    ],
    "crates/sin-server/src/http/handlers/api.rs": [
        ("pub async fn growth_quality", "load_growth_quality_report_live"),
        ("pub async fn welfare", "load_welfare_dashboard_report_live"),
        ("pub async fn policy_brief", "load_policy_brief_report_live"),
    ],
}

# Detect hardcoded numeric chart data arrays like `values: [1.2, 3.4, 5.6, 7.8]` inside Svelte UI files
HARDCODED_SERIES_RE = re.compile(
    r"values\s*:\s*\[\s*-?\d+(?:\.\d+)?(?:\s*,\s*-?\d+(?:\.\d+)?){3,}\s*\]",
    re.MULTILINE,
)


def _extract_fn_body(text: str, signature_prefix: str) -> str | None:
    idx = text.find(signature_prefix)
    if idx < 0:
        return None
    brace_start = text.find("{", idx)
    if brace_start < 0:
        return None
    depth = 0
    for pos in range(brace_start, len(text)):
        ch = text[pos]
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return text[brace_start : pos + 1]
    return text[brace_start:]


def audit_pg_first(root: Path) -> dict:
    errors: list[str] = []
    warnings: list[str] = []
    handlers_checked = 0
    svelte_files_checked = 0

    server_dir = root / "crates/sin-server"
    if not server_dir.is_dir():
        return {
            "handlers_checked": 0,
            "svelte_files_checked": 0,
            "errors": [],
            "warnings": [],
        }

    gemini_md = root / "GEMINI.md"
    if not gemini_md.is_file():
        errors.append("GEMINI.md tidak ditemukan di root repositori.")
    else:
        gtext = gemini_md.read_text(encoding="utf-8")
        if "INV-PG-FIRST" not in gtext:
            errors.append("GEMINI.md wajib memuat aturan `INV-PG-FIRST` (PostgreSQL-First Analytics).")

    for rel_path, checks in REQUIRED_LIVE_HANDLERS.items():
        fpath = root / rel_path
        if not fpath.is_file():
            errors.append(f"Berkas handler wajib tidak ditemukan: {rel_path}")
            continue
        text = fpath.read_text(encoding="utf-8")
        for sig, expected_loader in checks:
            handlers_checked += 1
            body = _extract_fn_body(text, sig)
            if body is None:
                errors.append(f"{rel_path}: handler `{sig}` tidak ditemukan.")
                continue
            if expected_loader not in body:
                errors.append(
                    f"{rel_path}: `{sig}` wajib memanggil `{expected_loader}` (PostgreSQL-first), dilarang hanya membaca JSON statis."
                )
            if "runtime.store()" not in body:
                errors.append(
                    f"{rel_path}: `{sig}` wajib meneruskan `runtime.store()` ke loader PostgreSQL."
                )

    ui_root = root / "crates/sin-server/resources/js"
    if ui_root.is_dir():
        for svelte_file in sorted(ui_root.rglob("*.svelte")):
            svelte_files_checked += 1
            content = svelte_file.read_text(encoding="utf-8")
            if HARDCODED_SERIES_RE.search(content):
                rel = svelte_file.relative_to(root).as_posix()
                errors.append(
                    f"{rel}: ditemukan larik angka chart yang di-hardcode langsung di Svelte; wajib berasal dari PostgreSQL via props/API."
                )

    return {
        "handlers_checked": handlers_checked,
        "svelte_files_checked": svelte_files_checked,
        "errors": errors,
        "warnings": warnings,
    }
