"""Hermetic unit tests for deterministic repo-governance checks."""

from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPTS_DIR))

from check_repo_drift import run_all_checks
from lib.calendar_render import render_markdown


def _seed_minimal_valid_repo(root: Path) -> None:
    """Create a minimal valid governance repository fixture inside a tempdir."""
    (root / ".git").mkdir()
    (root / "package.json").write_text('{"name": "test"}\n', encoding="utf-8")
    (root / "GEMINI.md").write_text(
        "# GEMINI.md\nUses `actor-registry.json`, `calm:validate`, `docs/roadmap/README.md`, `bun run check:all`.\n",
        encoding="utf-8",
    )
    (root / "AGENTS.md").write_text(
        "# AGENTS.md\nFollow [GEMINI.md](GEMINI.md) and `.agents/skills/repo-governance/SKILL.md`, run `bun run check:all`.\n",
        encoding="utf-8",
    )
    (root / "README.md").write_text(
        "# Test\nLinks: [V](docs/architecture/03-as-is-visual-diagrams.md) [R](docs/roadmap/README.md) `calm:validate` `check:all` `repo-governance`.\n",
        encoding="utf-8",
    )
    (root / ".agents" / "skills" / "repo-governance").mkdir(parents=True)
    (root / ".agents" / "skills" / "repo-governance" / "SKILL.md").write_text(
        "---\nname: repo-governance\ndescription: Governance fixture skill.\n---\n# Skill\n",
        encoding="utf-8",
    )

    (root / "architecture" / "as-is").mkdir(parents=True)
    (root / "architecture" / "as-is" / "ssn-sdi-mempawah-as-is.architecture.json").write_text("{}", encoding="utf-8")
    (root / "docs" / "architecture" / "as-is-generated" / "docs").mkdir(parents=True)
    (root / "docs" / "architecture" / "as-is-generated" / "docs" / "index.md").write_text("# CALM\n", encoding="utf-8")
    (root / "docs" / "architecture" / "03-as-is-visual-diagrams.md").write_text("# Diagrams\n\n## Overview\n", encoding="utf-8")

    (root / "docs" / "roadmap" / "phases").mkdir(parents=True)
    (root / "docs" / "roadmap" / "README.md").write_text(
        "# Roadmap\n- [Phase 1](phases/0001-0010-init.md#wave-1)\n", encoding="utf-8"
    )
    (root / "docs" / "roadmap" / "phases" / "0001-0010-init.md").write_text(
        "# Phases\n\n## Wave 1\n- [x] **`PH-0001` `[AGENT]`** Init done.\n- [ ] **`PH-0002` `[HUMAN]`** Pending task.\n",
        encoding="utf-8",
    )

    (root / "docs" / "references" / "00-index").mkdir(parents=True)
    (root / "docs" / "references" / "00-index" / "actor-registry.json").write_text(
        json.dumps({"actors": []}), encoding="utf-8"
    )
    (root / "docs" / "references" / "00-index" / "context-source-catalog.md").write_text("# Catalog\n", encoding="utf-8")
    seed_calendar(root, [])


def seed_calendar(root: Path, events: list[dict]) -> dict:
    """Write a calendar JSON plus its freshly rendered Markdown into a fixture repo."""
    index = root / "docs" / "references" / "00-index"
    index.mkdir(parents=True, exist_ok=True)
    data = {
        "schema_version": "1.0.0",
        "last_verified": "2026-12-04",
        "week_convention": "Minggu ke-N = tanggal 7(N-1)+1 sampai 7N.",
        "verification_levels": {"hipotesis": "perkiraan"},
        "events": events,
    }
    (index / "kalender-tenggat.json").write_text(json.dumps(data), encoding="utf-8")
    peta = root / "docs" / "references" / "03-kabupaten-kota" / "61.02-mempawah" / "kegiatan-rutin"
    peta.mkdir(parents=True, exist_ok=True)
    (peta / "peta-kegiatan-rutin-tunggangan.md").write_text("# Peta\n", encoding="utf-8")
    try:
        rendered = render_markdown(root, data)
    except (KeyError, ValueError):  # deliberately invalid events cannot be rendered
        rendered = ""
    (index / "kalender-tenggat.md").write_text(rendered, encoding="utf-8")
    return data


class RepoGovernanceTest(unittest.TestCase):
    def test_valid_fixture_passes_cleanly(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _seed_minimal_valid_repo(root)
            res = run_all_checks(root, with_calm=False)
            self.assertTrue(res["ok"], msg=res["errors"])
            self.assertEqual(res["sections"]["roadmap"]["done_checklist_items"], 1)
            self.assertEqual(res["sections"]["roadmap"]["total_checklist_items"], 2)

    def test_detects_broken_link_and_bad_anchor(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _seed_minimal_valid_repo(root)
            (root / "docs" / "roadmap" / "README.md").write_text(
                "# Roadmap\n[Missing](phases/nope.md) [BadAnchor](phases/0001-0010-init.md#no-such-heading)\n",
                encoding="utf-8",
            )
            res = run_all_checks(root, with_calm=False)
            self.assertFalse(res["ok"])
            joined = "\n".join(res["errors"])
            self.assertIn("broken relative target", joined)
            self.assertIn("missing heading anchor", joined)

    def test_detects_duplicate_and_out_of_order_phase_id(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _seed_minimal_valid_repo(root)
            (root / "docs" / "roadmap" / "phases" / "0001-0010-init.md").write_text(
                "# Phases\n- [x] **`PH-0002` `[AGENT]`** First\n- [ ] **`PH-0001` `[AGENT]`** Backwards\n- [ ] **`PH-0002` `[BAD]`** Dup\n",
                encoding="utf-8",
            )
            res = run_all_checks(root, with_calm=False)
            joined = "\n".join(res["errors"])
            self.assertIn("duplicate phase ID PH-0002", joined)
            self.assertIn("out-of-order phase PH-0001", joined)
            self.assertIn("invalid executor tag `[BAD]`", joined)

    def test_detects_portability_leak_and_invalid_json(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _seed_minimal_valid_repo(root)
            (root / "docs" / "architecture" / "03-as-is-visual-diagrams.md").write_text(
                "Bad path /home/someone/secret/file.txt\n", encoding="utf-8"
            )
            (root / "docs" / "references" / "00-index" / "actor-registry.json").write_text("{bad", encoding="utf-8")
            res = run_all_checks(root, with_calm=False)
            joined = "\n".join(res["errors"])
            self.assertIn("portability/secret violation", joined)
            self.assertIn("invalid JSON", joined)

    def test_detects_calm_actor_missing_or_unknown_entity_id(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _seed_minimal_valid_repo(root)
            (root / "architecture" / "as-is" / "ssn-sdi-mempawah-as-is.architecture.json").write_text(
                json.dumps(
                    {
                        "nodes": [
                            {"unique-id": "actor-ok", "node-type": "actor", "name": "Bad Actor (ghost-entity-id)"},
                            {"unique-id": "actor-notag", "node-type": "actor", "name": "Missing Entity Tag"},
                        ]
                    }
                ),
                encoding="utf-8",
            )
            res = run_all_checks(root, with_calm=False)
            joined = "\n".join(res["errors"])
            self.assertIn("unknown entity_id `ghost-entity-id`", joined)
            self.assertIn("missing canonical `(entity_id)` suffix", joined)


if __name__ == "__main__":
    unittest.main()
