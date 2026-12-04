"""Root governance documents (GEMINI.md, AGENTS.md, README.md) anti-bloat and anti-drift check."""

from __future__ import annotations

from pathlib import Path


def audit_root_governance_docs(root: Path) -> dict:
    """Enforce size caps and cross-reference invariants on GEMINI.md, AGENTS.md, and README.md."""
    errors: list[str] = []
    warnings: list[str] = []

    gemini = root / "GEMINI.md"
    agents = root / "AGENTS.md"
    readme = root / "README.md"

    if not gemini.is_file():
        errors.append("missing GEMINI.md at repository root")
    else:
        g_text = gemini.read_text(encoding="utf-8", errors="replace")
        g_lines = len(g_text.splitlines())
        if g_lines > 100:
            errors.append(f"GEMINI.md has {g_lines} lines (>100 limit; move detailed procedures to .agents/skills/)")
        for token in ("actor-registry.json", "calm:validate", "docs/roadmap/README.md", "check:all"):
            if token not in g_text:
                errors.append(f"GEMINI.md missing mandatory governance reference: `{token}`")

    if not agents.is_file():
        errors.append("missing AGENTS.md at repository root")
    else:
        a_text = agents.read_text(encoding="utf-8", errors="replace")
        a_lines = len(a_text.splitlines())
        if a_lines > 50:
            warnings.append(f"AGENTS.md has {a_lines} lines (>50 recommended thin bridge)")
        for token in ("GEMINI.md", ".agents/skills/repo-governance/SKILL.md", "bun run check:all"):
            if token not in a_text:
                errors.append(f"AGENTS.md missing required reference: `{token}`")

    if not readme.is_file():
        errors.append("missing README.md at repository root")
    else:
        r_text = readme.read_text(encoding="utf-8", errors="replace")
        for token in (
            "docs/architecture/03-as-is-visual-diagrams.md",
            "docs/roadmap/README.md",
            "calm:validate",
            "check:all",
            "repo-governance",
        ):
            if token not in r_text:
                errors.append(f"README.md missing up-to-date navigation/command token: `{token}`")

    return {"errors": errors, "warnings": warnings}
