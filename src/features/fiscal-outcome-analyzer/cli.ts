#!/usr/bin/env bun
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import {
  buildFiscalOutcomeAlignment,
  renderFiscalAlignmentMarkdown,
  type DjpkSeriesRow,
} from "./analyzer.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const DJPK_PATH = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.json",
);
const OPD_PATH = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-awal-23-opd-mempawah.json",
);
const LIVE_BRIDGE_PATH = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/live-db-bridge.json",
);
const OUT_MD = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/penyelarasan-fiskal-apbd-rpjmd-bpkad.md",
);

function main(): void {
  const djpk = JSON.parse(readFileSync(DJPK_PATH, "utf-8")) as { summary_series_2020_2026: DjpkSeriesRow[] };
  const opds = JSON.parse(readFileSync(OPD_PATH, "utf-8")) as {
    opds: Array<{ short_name: string; year_range_profiled?: number[]; dssd_indicators_total?: number; dssd_indicators_non_zero?: number }>;
  };
  const bpkad = opds.opds.find((o) => o.short_name === "BPKAD");
  const liveIds: string[] = existsSync(LIVE_BRIDGE_PATH)
    ? ((JSON.parse(readFileSync(LIVE_BRIDGE_PATH, "utf-8")) as { rpjmdRealizations?: Array<{ rpjmdId: string }> }).rpjmdRealizations ?? []).map((r) => r.rpjmdId)
    : [];

  const report = buildFiscalOutcomeAlignment({
    djpkSeries: djpk.summary_series_2020_2026,
    bpkadProfile: bpkad,
    rpjmdLiveIds: liveIds,
  });
  if (process.argv.includes("--json")) {
    process.stdout.write(JSON.stringify(report, null, 2) + "\n");
    return;
  }
  writeFileSync(OUT_MD, renderFiscalAlignmentMarkdown(report), "utf-8");
  console.log(
    `Wrote penyelarasan-fiskal-apbd-rpjmd-bpkad.md (TKDD delta=${report.fiscalSignals.tkddDeltaPct}%, BPKAD gaps=${report.bpkadDataHealth.gaps.length}).`,
  );
}

if (import.meta.main) {
  main();
}
