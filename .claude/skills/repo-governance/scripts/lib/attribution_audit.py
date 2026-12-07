"""Deterministic data-source attribution audit for charts, diagrams, and tables.

Enforces three architectural invariants across frontend Svelte components, Rust
chart builders, and curated editorial Markdown tables:
1. Make illegal states unrepresentable: reusable chart/table components require
   a non-optional `source: string` prop and render an explicit source footer.
2. No unattributed visual surfaces: no raw `<table>` or data `<svg>` outside
   approved attributed wrapper primitives, and every call site provides a
   non-empty `source=` attribute.
3. Curated editorial Markdown tables and Rust `ChartFigure` builders include
   explicit source attribution next to the rendered content.
"""

from __future__ import annotations

import argparse
import json
import re
from pathlib import Path

UI_ROOT_REL = "crates/sin-server/resources"
CHARTS_RS_REL = "crates/sin-server/src/services/charts.rs"
EDITORIAL_CATALOG_REL = "docs/references/00-index/editorial-catalog.json"

TABLE_PRIMITIVES = {"DataTableFigure.svelte"}
SVG_CHART_PRIMITIVES = {"WelfareLineChart.svelte"}
ATTRIBUTED_BAR_PRIMITIVES = {"WelfareBarChart.svelte"}
CALLSITE_SOURCE_COMPONENTS = ("WelfareLineChart", "WelfareBarChart", "DataTableFigure")

SOURCE_KEYWORDS_RE = re.compile(
    r"(?i)\b(?:sumber|source|catatan\s+sumber|rujukan|webapi|sp2kp|bps|kemendesa|djpk|bapenda|ojk|kemenkeu)\b"
)
FENCE_RE = re.compile(r"^\s*```")
MD_TABLE_SEP_RE = re.compile(r"^\s*\|[\s:\-\|]+\|\s*$")


def _extract_opening_tags(text: str, component_name: str) -> list[tuple[int, str]]:
    """Extract (1-based line, opening tag slice) for balanced `<Component ...>` tags."""
    matches: list[tuple[int, str]] = []
    pattern = re.compile(rf"<{component_name}\b")
    for m in pattern.finditer(text):
        start = m.start()
        lineno = text.count("\n", 0, start) + 1
        i = m.end()
        brace_depth = 0
        quote: str | None = None
        while i < len(text):
            ch = text[i]
            if quote:
                if ch == "\\" and i + 1 < len(text):
                    i += 2
                    continue
                if ch == quote:
                    quote = None
            else:
                if ch in ('"', "'", "`"):
                    quote = ch
                elif ch == "{":
                    brace_depth += 1
                elif ch == "}":
                    brace_depth = max(0, brace_depth - 1)
                elif ch == ">" and brace_depth == 0:
                    matches.append((lineno, text[start : i + 1]))
                    break
            i += 1
    return matches


def _has_non_empty_prop(tag_text: str, prop_name: str) -> bool:
    """Return True if opening tag supplies a non-empty literal, expression, or Svelte 5 shorthand prop."""
    if re.search(rf"(?<![\w=]){{\s*{prop_name}\s*}}", tag_text):
        return True
    lit = re.search(rf"\b{prop_name}\s*=\s*(['\"])(.*?)\1", tag_text, re.S)
    if lit:
        return bool(lit.group(2).strip())
    expr = re.search(rf"\b{prop_name}\s*=\s*\{{(.*?)\}}", tag_text, re.S)
    if expr:
        inner = expr.group(1).strip()
        if inner in ('""', "''", "``", "null", "undefined"):
            return False
        return bool(inner)
    return False


def _audit_svelte_tree(root: Path, errors: list[str]) -> tuple[int, int]:
    """Audit all .svelte files under crates/sin-server/resources for attribution."""
    ui_dir = root / UI_ROOT_REL
    if not ui_dir.is_dir():
        return 0, 0

    svelte_files = sorted(
        p for p in ui_dir.rglob("*.svelte") if "node_modules" not in p.parts
    )
    callsites_checked = 0

    for path in svelte_files:
        rel = path.relative_to(root).as_posix()
        name = path.name
        text = path.read_text(encoding="utf-8", errors="replace")

        if name in TABLE_PRIMITIVES:
            if not re.search(r"\bsource\s*:\s*string\b", text):
                errors.append(f"{rel}: table primitive must declare non-optional `source: string`")
            if "data-source-footer" not in text:
                errors.append(f"{rel}: table primitive must render `.data-source-footer`")
        elif "<table" in text and "data-ui-chrome" not in text:
            errors.append(
                f"{rel}: raw `<table>` forbidden in Svelte pages/panels; use `<DataTableFigure source=...>`"
            )

        if name in SVG_CHART_PRIMITIVES or name in ATTRIBUTED_BAR_PRIMITIVES:
            if not re.search(r"\bsource\s*:\s*string\b", text):
                errors.append(f"{rel}: chart component must declare non-optional `source: string`")
            if "data-source-footer" not in text:
                errors.append(f"{rel}: chart component must render `.data-source-footer`")
        elif name == "ChartFigure.svelte":
            if "chart-source" not in text or "source_citation" not in text:
                errors.append(f"{rel}: ChartFigure wrapper must render `chart.source_citation`")
        elif name == "CalmDiagramStage.svelte":
            if "data-source-footer" not in text or "source_json_path" not in text:
                errors.append(
                    f"{rel}: CalmDiagramStage must render `source_json_path` inside `.data-source-footer`"
                )
        else:
            for svg_m in re.finditer(r"<svg\b[^>]*>", text, re.S):
                tag = svg_m.group(0)
                if "data-ui-icon" in tag:
                    continue
                if 'role="img"' in tag or "chart" in tag.lower() or "viewBox" in tag:
                    errors.append(
                        f"{rel}: raw chart `<svg>` found outside attributed chart primitives; "
                        "extract into a `source: string` component or mark decorative icon with `data-ui-icon`"
                    )

        for comp in CALLSITE_SOURCE_COMPONENTS:
            for lineno, tag_text in _extract_opening_tags(text, comp):
                callsites_checked += 1
                if not _has_non_empty_prop(tag_text, "source"):
                    errors.append(
                        f"{rel}:{lineno}: `<{comp}>` is missing a non-empty `source=` data attribution prop"
                    )

        for lineno, tag_text in _extract_opening_tags(text, "ChartFigure"):
            callsites_checked += 1
            if not _has_non_empty_prop(tag_text, "chart"):
                errors.append(f"{rel}:{lineno}: `<ChartFigure>` is missing `chart={{...}}`")

    return len(svelte_files), callsites_checked


def _audit_rust_charts(root: Path, errors: list[str]) -> int:
    """Verify every built-in Rust ChartFigure struct requires & sets non-empty source_citation."""
    path = root / CHARTS_RS_REL
    if not path.is_file():
        return 0
    text = path.read_text(encoding="utf-8", errors="replace")
    if not re.search(r"pub\s+source_citation\s*:\s*String\b", text):
        errors.append(f"{CHARTS_RS_REL}: ChartFigure.source_citation must be non-optional `String`")

    builders = 0
    for m in re.finditer(r"(?<!struct\s)(?<!->\s)\bChartFigure\s*\{", text):
        start = m.end()
        brace_depth = 1
        i = start
        while i < len(text) and brace_depth > 0:
            if text[i] == "{":
                brace_depth += 1
            elif text[i] == "}":
                brace_depth -= 1
            i += 1
        body = text[start : i - 1]
        if "pub id:" in body or "id:" not in body:
            continue
        builders += 1
        src_m = re.search(
            r"source_citation\s*:\s*(?:format!\(\s*)?\"(.*?)\"(?:\.into\(\))?",
            body,
            re.S,
        )
        if not src_m:
            lineno = text.count("\n", 0, m.start()) + 1
            errors.append(f"{CHARTS_RS_REL}:{lineno}: ChartFigure missing `source_citation` literal/format!")
        elif not src_m.group(1).strip().startswith("Sumber:"):
            lineno = text.count("\n", 0, m.start()) + 1
            errors.append(
                f"{CHARTS_RS_REL}:{lineno}: ChartFigure.source_citation must start with `Sumber:`"
            )
    return builders


def _audit_editorial_tables(root: Path, errors: list[str]) -> int:
    """Verify every Markdown table in cataloged articles has attribution within 8 lines."""
    cat_path = root / EDITORIAL_CATALOG_REL
    if not cat_path.is_file():
        return 0
    try:
        catalog = json.loads(cat_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError:
        return 0

    tables_checked = 0
    for entry in catalog.get("entries", []):
        rel = entry.get("relative_path", "")
        if not rel:
            continue
        md_path = root / rel
        if not md_path.is_file():
            continue
        lines = md_path.read_text(encoding="utf-8", errors="replace").splitlines()
        in_fence = False
        i = 0
        while i < len(lines):
            if FENCE_RE.match(lines[i]):
                in_fence = not in_fence
                i += 1
                continue
            if (
                not in_fence
                and lines[i].lstrip().startswith("|")
                and i + 1 < len(lines)
                and MD_TABLE_SEP_RE.match(lines[i + 1])
            ):
                start = i
                i += 2
                while i < len(lines) and lines[i].lstrip().startswith("|"):
                    i += 1
                tables_checked += 1
                ctx = "\n".join(lines[max(0, start - 8) : min(len(lines), i + 8)])
                if not SOURCE_KEYWORDS_RE.search(ctx):
                    errors.append(
                        f"{rel}:{start + 1}: Markdown table lacks explicit source attribution within 8 lines"
                    )
            else:
                i += 1
    return tables_checked


def audit_attribution(root: Path) -> dict:
    """Run deterministic attribution checks across UI Svelte files, Rust charts, and editorial tables."""
    errors: list[str] = []
    svelte_files, callsites = _audit_svelte_tree(root, errors)
    rust_charts = _audit_rust_charts(root, errors)
    md_tables = _audit_editorial_tables(root, errors)
    return {
        "errors": errors,
        "warnings": [],
        "svelte_files_checked": svelte_files,
        "callsites_checked": callsites,
        "rust_charts_checked": rust_charts,
        "markdown_tables_checked": md_tables,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Deterministic chart/table source attribution guard.")
    parser.add_argument("--root", type=Path, default=None, help="Repository root path")
    parser.add_argument("--json", action="store_true", help="Emit machine-readable JSON")
    args = parser.parse_args()

    cur = (args.root or Path.cwd()).resolve()
    root = next(
        (c for c in [cur, *cur.parents] if (c / ".git").exists() and (c / "package.json").is_file()),
        cur,
    )
    report = audit_attribution(root)
    if args.json:
        print(json.dumps(report, indent=2, ensure_ascii=False))
    else:
        print(
            f"Attribution Audit: {report['svelte_files_checked']} Svelte files, "
            f"{report['callsites_checked']} visual callsites, "
            f"{report['rust_charts_checked']} Rust chart builders, "
            f"{report['markdown_tables_checked']} editorial tables checked "
            f"({len(report['errors'])} error(s))"
        )
        for err in report["errors"]:
            print(f"  ERROR: {err}")
    return 1 if report["errors"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
