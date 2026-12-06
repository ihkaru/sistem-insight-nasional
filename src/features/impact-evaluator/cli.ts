#!/usr/bin/env bun
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import {
  comparePrePostImpact,
  renderImpactDeltaMarkdown,
  type ImpactMetricsSnapshot,
} from "./evaluator.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const OPD_PATH = resolve(REPO_ROOT, "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-awal-23-opd-mempawah.json");
const BRIDGE_PATH = resolve(REPO_ROOT, "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/live-db-bridge.json");
const EPSS_MD_PATH = resolve(REPO_ROOT, "docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/peta-eviden-38-indikator-epss-mempawah.md");
const BASELINE_JSON = resolve(REPO_ROOT, "docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/baseline-pengukuran-dampak-pembinaan-2026.json");
const REPORT_MD = resolve(REPO_ROOT, "docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/laporan-pengukuran-dampak-pembinaan.md");

function captureCurrentMetrics(): ImpactMetricsSnapshot {
  const opdDoc = JSON.parse(readFileSync(OPD_PATH, "utf-8")) as {
    opds: Array<{
      lk01_kamus_sds_filled: boolean;
      ckan_xls_legacy_count: number;
      dssd_indicators_total: number;
      dssd_indicators_non_zero: number;
      year_range_profiled?: number[];
    }>;
  };
  const opds = opdDoc.opds;
  const staleOpdsLe2023 = opds.filter(
    (o) => !o.year_range_profiled || o.year_range_profiled.length < 2 || o.year_range_profiled[1] <= 2023,
  ).length;
  const lk01FilledOpds = opds.filter((o) => o.lk01_kamus_sds_filled).length;
  const xlsLegacyFileCount = opds.reduce((s, o) => s + (o.ckan_xls_legacy_count ?? 0), 0);
  const dssdTot = opds.reduce((s, o) => s + (o.dssd_indicators_total ?? 0), 0);
  const dssdNz = opds.reduce((s, o) => s + (o.dssd_indicators_non_zero ?? 0), 0);
  const dssdNonZeroPct = dssdTot > 0 ? Math.round((dssdNz / dssdTot) * 1000) / 10 : 0;

  const bridge = existsSync(BRIDGE_PATH)
    ? JSON.parse(readFileSync(BRIDGE_PATH, "utf-8"))
    : { anomalyOverview: { totalFlaggedRows: 0 }, rpjmdRealizations: [] };

  let epssReady = 0;
  if (existsSync(EPSS_MD_PATH)) {
    const md = readFileSync(EPSS_MD_PATH, "utf-8");
    epssReady = (md.match(/\| `siap` \|/g) ?? []).length;
  }

  return {
    snapshotDate: "2026-12-06",
    label: "Baseline Pra-Pembinaan 2026 (29-gate Eurostat/DQAF)",
    totalOpds: opds.length,
    staleOpdsLe2023,
    lk01FilledOpds,
    xlsLegacyFileCount,
    dssdNonZeroPct,
    rpjmdVerifiedCount: 16,
    rpjmdTotalCount: 26,
    liveFlaggedRows: bridge.anomalyOverview?.totalFlaggedRows ?? 0,
    epssReadyIndicators: epssReady,
    epssTotalIndicators: 38,
  };
}

function main(): void {
  const current = captureCurrentMetrics();
  const baseline: ImpactMetricsSnapshot = existsSync(BASELINE_JSON)
    ? (JSON.parse(readFileSync(BASELINE_JSON, "utf-8")) as ImpactMetricsSnapshot)
    : current;
  if (!existsSync(BASELINE_JSON)) {
    writeFileSync(BASELINE_JSON, JSON.stringify(baseline, null, 2) + "\n", "utf-8");
  }
  const report = comparePrePostImpact(baseline, current);
  if (process.argv.includes("--json")) {
    process.stdout.write(JSON.stringify(report, null, 2) + "\n");
    return;
  }
  writeFileSync(REPORT_MD, renderImpactDeltaMarkdown(report), "utf-8");
  console.log(
    `Wrote laporan-pengukuran-dampak-pembinaan.md (verdict=${report.overallVerdict}, EPSS ready=${current.epssReadyIndicators}/38, RPJMD=${current.rpjmdVerifiedCount}/26).`,
  );
}

if (import.meta.main) {
  main();
}
