"""Hermetic unit tests for deterministic chart/table data-source attribution audit."""

from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPT_DIR))

from lib.attribution_audit import audit_attribution


def _scaffold_clean_repo(root: Path) -> None:
    ui = root / "crates/sin-server/resources/js/components"
    (ui / "ui").mkdir(parents=True, exist_ok=True)
    (ui / "welfare").mkdir(parents=True, exist_ok=True)
    (ui / "architecture").mkdir(parents=True, exist_ok=True)
    (root / "crates/sin-server/src/services").mkdir(parents=True, exist_ok=True)
    (root / "docs/references/00-index").mkdir(parents=True, exist_ok=True)
    (root / "docs/articles").mkdir(parents=True, exist_ok=True)

    (ui / "ui/DataTableFigure.svelte").write_text(
        '<script lang="ts">let { source }: { source: string } = $props();</script>'
        '<table></table><footer class="data-source-footer">{source}</footer>',
        encoding="utf-8",
    )
    (ui / "ui/ChartFigure.svelte").write_text(
        '<figure><p class="chart-source">{chart.source_citation}</p></figure>',
        encoding="utf-8",
    )
    (ui / "welfare/WelfareLineChart.svelte").write_text(
        '<script lang="ts">let { source }: { source: string } = $props();</script>'
        '<svg viewBox="0 0 100 100"></svg><footer class="data-source-footer">{source}</footer>',
        encoding="utf-8",
    )
    (ui / "welfare/WelfareBarChart.svelte").write_text(
        '<script lang="ts">let { source }: { source: string } = $props();</script>'
        '<footer class="data-source-footer">{source}</footer>',
        encoding="utf-8",
    )
    (ui / "architecture/CalmDiagramStage.svelte").write_text(
        '<div class="calm-diagram-viewport"></div>'
        '<footer class="data-source-footer">{model.source_json_path}</footer>',
        encoding="utf-8",
    )
    (ui / "welfare/DemoPage.svelte").write_text(
        '<WelfareLineChart title="A" source="BPS Mempawah" />\n'
        '<ChartFigure {chart} />\n'
        '<DataTableFigure title="B" source="Bapenda Mempawah"><thead></thead></DataTableFigure>\n',
        encoding="utf-8",
    )
    (root / "crates/sin-server/src/services/charts.rs").write_text(
        "pub struct ChartFigure { pub id: String, pub source_citation: String }\n"
        'fn build() -> ChartFigure { ChartFigure { id: "x".into(), source_citation: format!("Sumber: BPS {}", 2026) } }\n',
        encoding="utf-8",
    )
    (root / "docs/articles/sample.md").write_text(
        "# Judul\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n*Sumber: BPS 2026.*\n",
        encoding="utf-8",
    )
    (root / "docs/references/00-index/editorial-catalog.json").write_text(
        json.dumps({"entries": [{"slug": "s", "relative_path": "docs/articles/sample.md"}]}),
        encoding="utf-8",
    )


class AttributionAuditTests(unittest.TestCase):
    def test_clean_repo_passes(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _scaffold_clean_repo(root)
            res = audit_attribution(root)
            self.assertEqual(res["errors"], [])
            self.assertEqual(res["callsites_checked"], 3)
            self.assertEqual(res["rust_charts_checked"], 1)
            self.assertEqual(res["markdown_tables_checked"], 1)

    def test_rejects_raw_table_and_missing_source_prop(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _scaffold_clean_repo(root)
            bad = root / "crates/sin-server/resources/js/components/welfare/BadPanel.svelte"
            bad.write_text(
                "<table><tr><td>1</td></tr></table>\n"
                '<WelfareBarChart title="No Source" />\n',
                encoding="utf-8",
            )
            res = audit_attribution(root)
            self.assertEqual(len(res["errors"]), 2)
            self.assertTrue(any("raw `<table>`" in e for e in res["errors"]))
            self.assertTrue(any("<WelfareBarChart>" in e for e in res["errors"]))

    def test_rejects_empty_source_and_unattributed_markdown_table(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _scaffold_clean_repo(root)
            (root / "crates/sin-server/resources/js/components/welfare/DemoPage.svelte").write_text(
                '<DataTableFigure title="Empty" source="   "><thead></thead></DataTableFigure>',
                encoding="utf-8",
            )
            (root / "docs/articles/sample.md").write_text(
                "| Indikator | Nilai |\n|---|---|\n| X | 10 |\n",
                encoding="utf-8",
            )
            res = audit_attribution(root)
            self.assertEqual(len(res["errors"]), 2)
            self.assertTrue(any("DataTableFigure" in e for e in res["errors"]))
            self.assertTrue(any("Markdown table lacks explicit source attribution" in e for e in res["errors"]))

    def test_rejects_rust_chart_without_sumber_prefix(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _scaffold_clean_repo(root)
            (root / "crates/sin-server/src/services/charts.rs").write_text(
                "pub struct ChartFigure { pub id: String, pub source_citation: String }\n"
                'fn build() -> ChartFigure { ChartFigure { id: "x".into(), source_citation: "BPS".into() } }\n',
                encoding="utf-8",
            )
            res = audit_attribution(root)
            self.assertEqual(len(res["errors"]), 1)
            self.assertIn("must start with `Sumber:`", res["errors"][0])


if __name__ == "__main__":
    unittest.main()
