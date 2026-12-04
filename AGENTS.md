# AGENTS.md — Sistem Insight Nasional

> Thin interoperability bridge for coding agents (Codex, Copilot, Claude Code, Antigravity). Canonical engineering rules live in [`GEMINI.md`](GEMINI.md).

## Mandatory Non-Negotiable Rules
1. **Self-Contained Portability:** Never write machine-local paths or raw secrets (`BPS_WEBAPI_KEY`, tokens) into tracked files.
2. **CALM-First & Canonical IDs:** Use `entity_id` from [`docs/references/00-index/actor-registry.json`](docs/references/00-index/actor-registry.json). Update FINOS CALM models before implementing services or connectors.
3. **New Context/Document Invariant:** Extract every `raw/*.pdf` (`<= 25 MB`), register sources in [`context-source-catalog.md`](docs/references/00-index/context-source-catalog.md), and sync `actor-registry.json`, `architecture/`, `docs/roadmap/`, and `README.md` when impacted.
4. **Skills on Demand:**
   - Architecture modeling: [`.agents/skills/calm/SKILL.md`](.agents/skills/calm/SKILL.md)
   - Docs, roadmap, `README.md`, & `GEMINI.md` updates: [`.agents/skills/repo-governance/SKILL.md`](.agents/skills/repo-governance/SKILL.md)
5. **Runtime:** Always use **Bun** (`bun install`, `bun run ...`, `bun test`).
6. **Mandatory Exit Gate Before Commit:**
   ```bash
   bun run check:all
   ```
