"""Hermetic unit tests for the deterministic guards (calendar, facts, Mermaid lint, mirror, watchers)."""

from __future__ import annotations

import json
import sys
import tempfile
import unittest
from datetime import date
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPTS_DIR))

import calendar_upcoming
import check_diagrams
import watch_external
from lib.calendar_audit import audit_calendar
from lib.calendar_core import occurrences, verify_snippet, week_window
from lib.calm_diagram_safety import audit_calm_diagram_safety
from lib.evidence_audit import audit_evidence_files
from lib.facts_audit import audit_facts
from lib.guard_registry import BEGIN, END, audit_guard_registry, render_table, sync_policy_doc
from lib.markdown_hygiene import audit_markdown_hygiene, check_markdown_text
from lib.skill_mirror import audit_agent_skills_spec, audit_skill_mirror, sync_skill_mirror
from test_check_repo_drift import _seed_minimal_valid_repo, seed_calendar


def yearly(month: int, week: int, **extra) -> dict:
    return {"kind": "recurring", "rule": {"freq": "yearly", "month": month, "week": week}, **extra}


class OccurrenceTest(unittest.TestCase):
    def test_week_window_follows_repo_convention_and_caps_at_month_end(self) -> None:
        self.assertEqual(week_window(2027, 2, 2), (date(2027, 2, 8), date(2027, 2, 14)))
        self.assertEqual(week_window(2027, 2, 5), (date(2027, 2, 28), date(2027, 2, 28)))

    def test_yearly_week_rule_yields_latest_date_of_the_week(self) -> None:
        got = occurrences(yearly(2, 2), date(2027, 1, 1), date(2027, 12, 31))
        self.assertEqual(got, [date(2027, 2, 14)])

    def test_years_filter_excludes_other_years(self) -> None:
        event = yearly(6, 1, years=[2027])
        self.assertEqual(occurrences(event, date(2028, 1, 1), date(2028, 12, 31)), [])
        self.assertEqual(len(occurrences(event, date(2027, 1, 1), date(2027, 12, 31))), 1)

    def test_monthly_day_is_clamped_to_short_months(self) -> None:
        event = {"kind": "recurring", "rule": {"freq": "monthly", "day": 31}}
        got = occurrences(event, date(2027, 2, 1), date(2027, 3, 31))
        self.assertEqual(got, [date(2027, 2, 28), date(2027, 3, 31)])

    def test_weekly_and_daily_working_days(self) -> None:
        weekly = {"kind": "recurring", "rule": {"freq": "weekly", "weekday": "Mon"}}
        self.assertEqual(len(occurrences(weekly, date(2027, 1, 4), date(2027, 1, 18))), 3)
        daily = {"kind": "recurring", "rule": {"freq": "daily", "working_days": True}}
        self.assertEqual(len(occurrences(daily, date(2027, 1, 4), date(2027, 1, 10))), 5)

    def test_target_year_ends_on_31_december(self) -> None:
        event = {"kind": "target", "year": 2028}
        self.assertEqual(occurrences(event, date(2028, 1, 1), date(2028, 12, 31)), [date(2028, 12, 31)])


class SnippetTest(unittest.TestCase):
    def test_snippet_matching_ignores_line_breaks_and_reports_misses(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "a.txt").write_text("paling  lambat\npada minggu kedua", encoding="utf-8")
            cache: dict[str, str] = {}
            self.assertIsNone(verify_snippet(root, {"file": "a.txt", "snippet": "paling lambat pada minggu kedua"}, cache))
            self.assertIn("not found", verify_snippet(root, {"file": "a.txt", "snippet": "minggu ketiga"}, cache))
            self.assertIn("missing", verify_snippet(root, {"file": "nope.txt", "snippet": "x"}, cache))


class CalendarAuditTest(unittest.TestCase):
    def _repo(self, events: list[dict]):
        tmp = tempfile.TemporaryDirectory()
        root = Path(tmp.name)
        _seed_minimal_valid_repo(root)
        (root / "docs" / "references" / "00-index" / "actor-registry.json").write_text(
            json.dumps({"actors": [{"entity_id": "kab-x"}]}), encoding="utf-8"
        )
        (root / "docs" / "roadmap" / "phases" / "0001-0010-init.md").write_text(
            "# Phases\n\n## Wave 1\n- [x] **`PH-0001` `[AGENT]`** Init done.\n- [ ] **`PH-0002` `[HUMAN]`** Pending task.\n", encoding="utf-8"
        )
        (root / "evidence.txt").write_text("Tenggat paling lambat minggu kedua bulan Februari", encoding="utf-8")
        seed_calendar(root, events)
        return tmp, root

    def _event(self, **over) -> dict:
        base = {
            "id": "CAL-X", "title": "X", "category": "siklus-daerah", "kind": "recurring",
            "rule": {"freq": "yearly", "month": 2, "week": 2}, "owners": ["kab-x"], "roadmap": ["PH-0002"],
            "verification": "teks-diarsipkan",
            "evidence": {"file": "evidence.txt", "snippet": "paling lambat minggu kedua bulan Februari"},
        }
        base.update(over)
        return base

    def test_valid_event_passes(self) -> None:
        tmp, root = self._repo([self._event()])
        with tmp:
            self.assertEqual(audit_calendar(root)["errors"], [])

    def test_unverifiable_claims_and_dangling_references_are_rejected(self) -> None:
        cases = {
            "requires evidence": self._event(evidence=None),
            "not found": self._event(evidence={"file": "evidence.txt", "snippet": "tidak ada"}),
            "not in actor-registry": self._event(owners=["ghost"]),
            "not found in docs/roadmap": self._event(roadmap=["PH-9999"]),
            "unknown category": self._event(category="lain"),
            "needs month": self._event(rule={"freq": "yearly"}),
            "requires https source_url": self._event(verification="sumber-web-sekunder", evidence=None),
        }
        for expected, event in cases.items():
            if event.get("evidence") is None:
                event.pop("evidence", None)
            tmp, root = self._repo([event])
            with tmp:
                errors = " | ".join(audit_calendar(root)["errors"])
                self.assertIn(expected, errors, msg=f"{expected!r} not reported, got: {errors}")

    def test_duplicate_ids_and_stale_markdown_are_rejected(self) -> None:
        tmp, root = self._repo([self._event(), self._event()])
        with tmp:
            self.assertIn("duplicate id", " ".join(audit_calendar(root)["errors"]))
        tmp, root = self._repo([self._event()])
        with tmp:
            md = root / "docs" / "references" / "00-index" / "kalender-tenggat.md"
            md.write_text(md.read_text(encoding="utf-8") + "edit tangan\n", encoding="utf-8")
            self.assertIn("stale", " ".join(audit_calendar(root)["errors"]))


class FactsAuditTest(unittest.TestCase):
    def _repo(self, claim: str):
        tmp = tempfile.TemporaryDirectory()
        root = Path(tmp.name)
        (root / "architecture" / "as-is").mkdir(parents=True)
        calm = {"nodes": [{"node-type": "actor"}, {"node-type": "actor"}, {"node-type": "system"}], "controls": {"a": {}}, "relationships": [], "flows": []}
        (root / "architecture" / "as-is" / "ssn-sdi-mempawah-as-is.architecture.json").write_text(json.dumps(calm), encoding="utf-8")
        (root / "README.md").write_text(claim, encoding="utf-8")
        index = root / "docs" / "references" / "00-index"
        index.mkdir(parents=True)
        (index / "fact-assertions.json").write_text(json.dumps({"assertions": [{"file": "README.md", "pattern": r"(\d+) pemeran", "fact": "calm.actors"}]}), encoding="utf-8")
        return tmp, root

    def test_matching_claim_passes(self) -> None:
        tmp, root = self._repo("Model memuat 2 pemeran.")
        with tmp:
            self.assertEqual(audit_facts(root)["errors"], [])

    def test_stale_number_is_reported(self) -> None:
        tmp, root = self._repo("Model memuat 14 pemeran.")
        with tmp:
            self.assertIn("states 14, actual calm.actors=2", " ".join(audit_facts(root)["errors"]))

    def test_vanished_claim_is_reported(self) -> None:
        tmp, root = self._repo("Tidak ada angka di sini.")
        with tmp:
            self.assertIn("claim not found", " ".join(audit_facts(root)["errors"]))

    def test_rpjmd_and_dossier_facts_are_computed(self) -> None:
        from lib.calendar_core import RPJMD_REL
        from lib.facts_audit import DOSSIER_DIR_REL, compute_facts

        header = "| Sasaran | Indikator | 2025 | 2026 | 2027 | 2028 | 2029 | 2030 | Wali / Pengampu Data Utama |\n"
        rows = (
            "| *(Indikator Tujuan)* | IPM (Indeks) | 1 | 2 | 3 | 4 | 5 | 6 | **BPS** + dinas |\n"
            "| Sasaran | Nilai Sakip (Nilai) | 1 | 2 | 3 | 4 | 5 | 6 | `inspektorat-daerah` |\n"
        )
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rpjmd = root / RPJMD_REL
            rpjmd.parent.mkdir(parents=True)
            rpjmd.write_text(header + "| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :--- |\n" + rows, encoding="utf-8")
            dossiers = root / DOSSIER_DIR_REL
            dossiers.mkdir(parents=True)
            (dossiers / "01-ipm.md").write_text("x", encoding="utf-8")
            (dossiers / "02-sakip.md").write_text("x", encoding="utf-8")
            (dossiers / "README.md").write_text("index", encoding="utf-8")
            facts = compute_facts(root)
            self.assertEqual((facts["rpjmd.indicators"], facts["rpjmd.bps_pengampu"], facts["dossier.files"]), (2, 1, 2))

    def test_guard_and_slice_counts_are_computed(self) -> None:
        from lib.facts_audit import compute_facts

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs" / "architecture").mkdir(parents=True)
            (root / "docs" / "architecture" / "guard-registry.json").write_text(json.dumps({"guards": [{}, {}, {}]}), encoding="utf-8")
            (root / "src" / "features" / "a").mkdir(parents=True)
            (root / "src" / "features" / "b").mkdir()
            (root / "src" / "features" / "stray.txt").write_text("x", encoding="utf-8")
            facts = compute_facts(root)
            self.assertEqual((facts["guards.count"], facts["slices.count"]), (3, 2))


class EvidenceAuditTest(unittest.TestCase):
    def _repo(self, entry: dict):
        tmp = tempfile.TemporaryDirectory()
        root = Path(tmp.name)
        index = root / "docs" / "references" / "00-index"
        index.mkdir(parents=True)
        (index / "fact-assertions.json").write_text(json.dumps({"assertions": [], "evidence_json": ["data.json"]}), encoding="utf-8")
        (root / "data.json").write_text(json.dumps({"entries": [entry]}), encoding="utf-8")
        (root / "reg.txt").write_text("Pengecer wajib menjual MGR dengan harga di bawah atau sama dengan HET. HET ditetapkan oleh Menteri.", encoding="utf-8")
        return tmp, root

    def test_quoted_claim_passes_and_invented_number_is_rejected(self) -> None:
        good = {"id": "a", "verification": "teks-diarsipkan", "evidence": {"file": "reg.txt", "snippet": "HET ditetapkan oleh Menteri"}}
        tmp, root = self._repo(good)
        with tmp:
            self.assertEqual(audit_evidence_files(root)["errors"], [])
        # The Minyakita case: a number attributed to a regulation whose text does not contain it.
        bad = {"id": "b", "verification": "teks-diarsipkan", "evidence": {"file": "reg.txt", "snippet": "HET sebesar Rp 15.700 per liter"}}
        tmp, root = self._repo(bad)
        with tmp:
            self.assertIn("snippet not found", " ".join(audit_evidence_files(root)["errors"]))

    def test_secondary_entries_must_declare_their_source(self) -> None:
        tmp, root = self._repo({"id": "c", "verification": "sumber-web-sekunder"})
        with tmp:
            self.assertIn("source_note", " ".join(audit_evidence_files(root)["errors"]))


class GuardRegistryTest(unittest.TestCase):
    def _repo(self, guards: list[dict], scripts: dict | None = None):
        tmp = tempfile.TemporaryDirectory()
        root = Path(tmp.name)
        (root / ".agents/skills/repo-governance/scripts").mkdir(parents=True)
        (root / ".agents/skills/repo-governance/scripts/check_repo_drift.py").write_text('"calendar": audit(),\n', encoding="utf-8")
        (root / ".githooks").mkdir()
        (root / ".githooks/pre-commit").write_text("#!/usr/bin/env python3\n", encoding="utf-8")
        (root / ".github/workflows").mkdir(parents=True)
        (root / ".github/workflows/ci.yml").write_text("run: bun run check:thing\n", encoding="utf-8")
        (root / "package.json").write_text(json.dumps({"scripts": scripts if scripts is not None else {"check:thing": "python3 x/thing.py"}}), encoding="utf-8")
        (root / "docs/architecture").mkdir(parents=True)
        registry = {"non_guard_scripts": {}, "guards": guards}
        (root / "docs/architecture/guard-registry.json").write_text(json.dumps(registry), encoding="utf-8")
        (root / "docs/architecture/04-penjagaan-deterministik.md").write_text(f"x\n{BEGIN}\n{END}\n", encoding="utf-8")
        sync_policy_doc(root)
        return tmp, root

    def _guard(self, **over) -> dict:
        base = {"id": "g", "what": "w", "tier": "pre-commit", "command": "drift:calendar", "network": False, "clock": False, "rationale": "r"}
        base.update(over)
        return base

    def test_honest_registry_passes(self) -> None:
        guards = [self._guard(), self._guard(id="c", tier="ci", command="script:check:thing", workflow="ci.yml")]
        tmp, root = self._repo(guards)
        with tmp:
            self.assertEqual(audit_guard_registry(root)["errors"], [])

    def test_pre_commit_guard_may_not_depend_on_network_or_clock(self) -> None:
        for flag in ("network", "clock"):
            tmp, root = self._repo([self._guard(**{flag: True})])
            with tmp:
                self.assertIn("must not depend on network or clock", " ".join(audit_guard_registry(root)["errors"]))

    def test_scheduled_must_justify_itself_and_commands_must_exist(self) -> None:
        cases = {
            "deterministic": self._guard(tier="scheduled", workflow="ci.yml", command="drift:calendar"),
            "check_repo_drift.py has no section": self._guard(command="drift:ghost"),
            "package.json has no script": self._guard(command="script:ghost"),
            "does not run": self._guard(tier="ci", command="script:check:other", workflow="ci.yml"),
        }
        for expected, guard in cases.items():
            tmp, root = self._repo([guard], scripts={"check:thing": "python3 thing.py", "check:other": "python3 other.py"})
            with tmp:
                self.assertIn(expected, " ".join(audit_guard_registry(root)["errors"]), msg=expected)

    def test_unregistered_guard_script_and_stale_table_are_rejected(self) -> None:
        tmp, root = self._repo([self._guard()], scripts={"check:orphan": "python3 o.py"})
        with tmp:
            self.assertIn("neither a registered guard", " ".join(audit_guard_registry(root)["errors"]))
        tmp, root = self._repo([self._guard()])
        with tmp:
            doc = root / "docs/architecture/04-penjagaan-deterministik.md"
            doc.write_text(doc.read_text(encoding="utf-8").replace("`g`", "`edited`"), encoding="utf-8")
            self.assertIn("stale", " ".join(audit_guard_registry(root)["errors"]))
            self.assertIn("`g`", render_table(json.loads((root / "docs/architecture/guard-registry.json").read_text(encoding="utf-8"))))


class DiagramSafetyTest(unittest.TestCase):
    def _repo(self, calm: dict):
        tmp = tempfile.TemporaryDirectory()
        root = Path(tmp.name)
        (root / "architecture" / "as-is").mkdir(parents=True)
        (root / "architecture" / "as-is" / "ssn-sdi-mempawah-as-is.architecture.json").write_text(json.dumps(calm), encoding="utf-8")
        return tmp, root

    def test_clean_model_passes_and_bad_characters_fail(self) -> None:
        clean = {"nodes": [{"unique-id": "n1", "name": "Bank Oneda (satudata)"}], "relationships": [{"unique-id": "r1", "description": "Mengirim data"}], "flows": []}
        tmp, root = self._repo(clean)
        with tmp:
            self.assertEqual(audit_calm_diagram_safety(root)["errors"], [])
        dirty = {
            "nodes": [
                {"unique-id": "n1", "name": "Acuan HET, HAP"},
                {"unique-id": "n2", "name": "23 OPD Sistem+"},
            ],
            "relationships": [{"unique-id": "r1", "description": "a; b"}],
            "flows": [{"unique-id": "f1", "transitions": [{"sequence-number": 1, "description": "x # y"}]}],
        }
        tmp, root = self._repo(dirty)
        with tmp:
            errors = audit_calm_diagram_safety(root)["errors"]
            self.assertEqual(len(errors), 5)

    def test_structural_parity_detects_missing_generated_node_or_svg(self) -> None:
        from lib.portability_and_calm import audit_calm_sync

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "architecture/as-is").mkdir(parents=True)
            (root / "architecture/url-mapping.json").write_text("{}", encoding="utf-8")
            (root / "architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json").write_text(
                json.dumps({
                    "nodes": [{"unique-id": "sys-a", "node-type": "system", "name": "Sistem A"}],
                    "relationships": [],
                    "flows": [{"unique-id": "flow-a", "name": "Alur A", "transitions": []}],
                }),
                encoding="utf-8",
            )
            gen = root / "docs/architecture/as-is-generated/docs"
            (gen / "_diagrams").mkdir(parents=True)
            (gen / "nodes").mkdir(parents=True)
            (gen / "flows/_diagrams").mkdir(parents=True)
            (gen / "index.md").write_text("# Docs\n", encoding="utf-8")
            (gen / "_diagrams/index-1.svg").write_text("<svg/>", encoding="utf-8")
            (gen / "flows/flow-a.md").write_text("# Flow\n", encoding="utf-8")
            # Missing nodes/sys-a.md and flows/_diagrams/flow-a-1.svg must fail deterministically
            errs = audit_calm_sync(root, run_cli=False)["errors"]
            joined = "\n".join(errs)
            self.assertIn("node IDs out of sync", joined)
            self.assertIn("missing flow SVG", joined)


class SkillMirrorTest(unittest.TestCase):
    def test_drift_is_detected_and_sync_repairs_it_ignoring_pycache(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for base in (".agents/skills/s", ".claude/skills/s"):
                (root / base).mkdir(parents=True)
                (root / base / "SKILL.md").write_text("same", encoding="utf-8")
            (root / ".agents/skills/s/__pycache__").mkdir()
            (root / ".agents/skills/s/__pycache__/x.pyc").write_bytes(b"1")
            self.assertEqual(audit_skill_mirror(root)["errors"], [])
            (root / ".agents/skills/s/new.py").write_text("print(1)", encoding="utf-8")
            (root / ".agents/skills/s/SKILL.md").write_text("changed", encoding="utf-8")
            self.assertEqual(len(audit_skill_mirror(root)["errors"]), 2)
            sync_skill_mirror(root)
            self.assertEqual(audit_skill_mirror(root)["errors"], [])

    def test_agent_skills_open_standard_spec_validation(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            ok_dir = root / ".agents/skills/my-skill"
            ok_dir.mkdir(parents=True)
            (ok_dir / "SKILL.md").write_text(
                "---\nname: my-skill\ndescription: >-\n  Valid multiline description.\n---\n# Ok\n",
                encoding="utf-8",
            )
            self.assertEqual(audit_agent_skills_spec(root), [])

            bad_dir = root / ".agents/skills/bad-skill"
            bad_dir.mkdir(parents=True)
            (bad_dir / "SKILL.md").write_text(
                "---\nname: wrong-name\ndescription: \"\"\n---\n# Bad\n",
                encoding="utf-8",
            )
            errs = audit_agent_skills_spec(root)
            self.assertEqual(len(errs), 2)


class UpcomingTest(unittest.TestCase):
    DATA = {
        "last_verified": "2026-12-04",
        "events": [
            {"id": "A", "title": "A", "category": "siklus-daerah", "kind": "recurring", "rule": {"freq": "yearly", "month": 2, "week": 2}, "verification": "teks-diarsipkan"},
            {"id": "B", "title": "B", "category": "tpid-harga", "kind": "recurring", "rule": {"freq": "weekly", "weekday": "Mon"}, "verification": "hipotesis", "retrieved": "2026-01-01"},
        ],
    }

    def test_upcoming_is_a_pure_function_of_the_given_date(self) -> None:
        rows = calendar_upcoming.upcoming(self.DATA, date(2027, 1, 31), 30)
        self.assertEqual([(r["id"], r["t_minus"]) for r in rows], [("A", 14)])
        with_routine = calendar_upcoming.upcoming(self.DATA, date(2027, 1, 31), 30, include_routine=True)
        self.assertGreater(len(with_routine), 1)

    def test_stale_flags_only_unverified_evidence_older_than_threshold(self) -> None:
        old = calendar_upcoming.stale(self.DATA, date(2026, 12, 4), 180)
        self.assertEqual([s["id"] for s in old], ["B"])
        self.assertEqual(calendar_upcoming.stale(self.DATA, date(2026, 3, 1), 180), [])


class WatchExternalTest(unittest.TestCase):
    SPEC = {"id": "variant", "expect_status": 200, "row_keys": ["id", "kode_kbki"], "must_contain": {"id": 517}}

    def test_render_path_substitutes_relative_dates(self) -> None:
        self.assertEqual(watch_external.render_path("a={today-14d}&b={today}", date(2026, 12, 4)), "a=2026-11-20&b=2026-12-04")

    def test_healthy_response_has_no_findings(self) -> None:
        body = json.dumps({"data": [{"id": 517, "kode_kbki": ""}]}).encode()
        self.assertEqual(watch_external.check_endpoint(self.SPEC, 200, body, []), [])

    def test_schema_drift_missing_record_and_pii_are_reported(self) -> None:
        body = json.dumps({"data": [{"id": 1, "creator": {"nama": "x"}}]}).encode()
        kinds = {f["kind"] for f in watch_external.check_endpoint(self.SPEC, 200, body, ["creator"])}
        self.assertEqual(kinds, {"schema-drift", "record-missing", "pii-fields-present"})

    def test_access_changes_are_distinguished_from_plain_status_errors(self) -> None:
        protected = {"id": "p", "expect_status": 401, "row_keys": []}
        public = {"id": "q", "expect_status": 200, "row_keys": []}
        self.assertEqual(watch_external.check_endpoint(protected, 200, b"{}", [])[0]["kind"], "access-opened")
        self.assertEqual(watch_external.check_endpoint(public, 401, b"{}", [])[0]["kind"], "access-closed")
        self.assertEqual(watch_external.check_endpoint(public, 500, b"", [])[0]["kind"], "status")

    def test_regulation_watch_detects_appearance_by_slug(self) -> None:
        item = {"id": "pm17", "slug_regex": "permendagri-no-17-tahun-2026", "expected": "absent"}
        absent = '<a href="/Details/1/perbup-kab-x-no-17-tahun-2026">x</a>'
        present = absent + '<a href="/Details/2/permendagri-no-17-tahun-2026-pedoman-apbd">y</a>'
        self.assertFalse(watch_external.check_regulation(item, absent)["changed"])
        result = watch_external.check_regulation(item, present)
        self.assertTrue(result["changed"])
        self.assertEqual(result["matches"], ["https://peraturan.bpk.go.id/Details/2/permendagri-no-17-tahun-2026-pedoman-apbd"])


class DiagramJudgeTest(unittest.TestCase):
    def test_parse_and_judge(self) -> None:
        ok = check_diagrams.parse_docify_output("info Exported 97/97 diagrams to SVG via Google Chrome")
        self.assertEqual(check_diagrams.judge(ok, {"a"}, {"a"}), [])
        bad = check_diagrams.parse_docify_output("Exported 96/97 diagrams\nFailed to render mermaid diagram #1 in x.md")
        problems = check_diagrams.judge(bad, {"a", "b"}, {"a"})
        self.assertEqual(len(problems), 3)
        self.assertTrue(check_diagrams.judge(check_diagrams.parse_docify_output(""), set(), set()))


class MarkdownHygieneTest(unittest.TestCase):
    def test_clean_markdown_passes_with_sic_verbatim_quote(self) -> None:
        doc = (
            "---\ntitle: Sample\n---\n\n"
            "# Judul Bersih\n\n"
            "| Kolom | Nilai |\n|---|---|\n| Pembangungan `[sic]` | 1 |\n"
        )
        errs, warns = check_markdown_text(doc, "sample.md")
        self.assertEqual(errs, [])
        self.assertEqual(warns, [])

    def test_detects_pdf_artifacts_broken_table_and_typos(self) -> None:
        bad = (
            "#### [Page 1]\n"
            "| A | B |\n"
            "tanpa penutup\n"
            "| bar | baris terpotong\n"
            "1.\n2.\n"
            "Kegiatan sekotal ini berjalan\n"
            "baris satu tidak selesai\n"
            "dilanjutkan huruf kecil\n"
            "satu baris lagi tanpa tanda baca\n"
            "lanjut lagi\n"
            "baris ketiga terpotong\n"
            "lanjut ketiga\n"
            "baris keempat terpotong\n"
            "lanjut keempat\n"
        )
        errs, _ = check_markdown_text(bad, "bad.md")
        joined = "\n".join(errs)
        self.assertIn("broken Markdown table row", joined)
        self.assertIn("stray empty list marker", joined)
        self.assertIn("raw PDF page marker", joined)
        self.assertIn("forced PDF hard line-wraps", joined)
        self.assertIn("typo/non-baku", joined)

    def test_audit_scans_repo_directory_cleanly(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs").mkdir()
            (root / "docs" / "ok.md").write_text("# Valid\n\nKalimat utuh satu baris.\n", encoding="utf-8")
            (root / "docs" / "crlf.md").write_bytes(b"# CRLF\r\n\r\nBad line ending.\r\n")
            res = audit_markdown_hygiene(root)
            self.assertEqual(res["files_checked"], 2)
            self.assertEqual(len(res["errors"]), 1)
            self.assertIn("CR/CRLF", res["errors"][0])


if __name__ == "__main__":
    unittest.main()
