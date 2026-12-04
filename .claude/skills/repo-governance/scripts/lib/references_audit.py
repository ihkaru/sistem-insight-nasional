"""Deterministic JSON validity, raw/extracted companion, and catalog coverage audit."""

from __future__ import annotations

import json
from pathlib import Path


def audit_references_and_json(root: Path) -> dict:
    """Validate JSON files, non-empty raw/extracted artifacts, and catalog coverage."""
    errors: list[str] = []
    warnings: list[str] = []
    json_checked = 0
    pdf_checked = 0

    for base_rel in ("architecture", "docs/references"):
        base_dir = root / base_rel
        if not base_dir.is_dir():
            continue
        for jf in sorted(base_dir.rglob("*.json")):
            json_checked += 1
            try:
                json.loads(jf.read_text(encoding="utf-8"))
            except Exception as exc:  # noqa: BLE001
                errors.append(f"{jf.relative_to(root).as_posix()}: invalid JSON -> {exc}")

    catalog_path = root / "docs" / "references" / "00-index" / "context-source-catalog.md"
    catalog_text = (
        catalog_path.read_text(encoding="utf-8", errors="replace")
        if catalog_path.is_file()
        else ""
    )

    refs_dir = root / "docs" / "references"
    if refs_dir.is_dir():
        for pdf in sorted(refs_dir.rglob("*.pdf")):
            pdf_checked += 1
            rel = pdf.relative_to(root).as_posix()
            if pdf.stat().st_size == 0:
                errors.append(f"{rel}: empty 0-byte PDF file")
                continue

            # Check companion extracted txt when inside a raw/ folder
            if "/raw/" in f"/{rel}":
                ext_rel = rel.replace("/raw/", "/extracted/", 1).rsplit(".", 1)[0] + ".txt"
                ext_path = root / ext_rel
                if not ext_path.is_file():
                    # Check if a matching markdown extraction exists beside/above
                    md_alt = pdf.parent.parent / (pdf.stem.lower() + ".md")
                    if not md_alt.is_file():
                        warnings.append(f"{rel}: missing extracted companion text ({ext_rel})")
                elif ext_path.stat().st_size == 0:
                    errors.append(f"{ext_rel}: empty 0-byte extracted text")

            if catalog_text and pdf.name not in catalog_text:
                # Allowed if parent training batch folder is indexed (e.g. romantik-2026)
                parent_name = pdf.parent.name
                if parent_name not in catalog_text:
                    warnings.append(f"{rel}: not explicitly listed in context-source-catalog.md")

    return {
        "json_checked": json_checked,
        "pdf_checked": pdf_checked,
        "errors": errors,
        "warnings": warnings,
    }
