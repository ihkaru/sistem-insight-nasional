"""Unit tests for deterministic PostgreSQL-First Analytics auditor (`INV-PG-FIRST`)."""

from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

from lib.pg_first_audit import audit_pg_first


class TestPgFirstAudit(unittest.TestCase):
    def test_repo_passes_pg_first_audit(self) -> None:
        root = Path(__file__).resolve().parents[4]
        res = audit_pg_first(root)
        self.assertEqual(res["errors"], [], f"Unexpected PG-First violations: {res['errors']}")
        self.assertGreaterEqual(res["handlers_checked"], 7)
        self.assertGreaterEqual(res["svelte_files_checked"], 30)

    def test_blocks_hardcoded_numeric_series_and_static_handler_bypass(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "GEMINI.md").write_text("# Repo\nINV-PG-FIRST\n", encoding="utf-8")
            web_rs = root / "crates/sin-server/src/http/handlers/web.rs"
            api_rs = root / "crates/sin-server/src/http/handlers/api.rs"
            web_rs.parent.mkdir(parents=True, exist_ok=True)
            web_rs.write_text(
                "pub async fn growth_quality() { load_growth_quality_report(); }\n"
                "pub async fn welfare() { load_welfare_dashboard_report(); }\n"
                "pub async fn policy_brief() { load_policy_brief_report(); }\n"
                "pub async fn policy_deck() { load_policy_brief_report(); }\n",
                encoding="utf-8",
            )
            api_rs.write_text(
                "pub async fn growth_quality() { load_growth_quality_report(); }\n"
                "pub async fn welfare() { load_welfare_dashboard_report(); }\n"
                "pub async fn policy_brief() { load_policy_brief_report(); }\n",
                encoding="utf-8",
            )
            bad_svelte = root / "crates/sin-server/resources/js/pages/BadChart.svelte"
            bad_svelte.parent.mkdir(parents=True, exist_ok=True)
            bad_svelte.write_text(
                "<script>const s = { values: [5.1, 5.2, 5.3, 5.4] };</script>\n",
                encoding="utf-8",
            )
            res = audit_pg_first(root)
            self.assertGreaterEqual(len(res["errors"]), 8)
            self.assertTrue(any("BadChart.svelte" in e for e in res["errors"]))
            self.assertTrue(any("load_growth_quality_report_live" in e for e in res["errors"]))


if __name__ == "__main__":
    unittest.main()
