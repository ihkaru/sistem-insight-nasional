#!/usr/bin/env bun
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { defaultSinRunner, type SinAnomalySummary } from "../../shared/sin-client.ts";
import {
  buildEpssEvidenceMap,
  buildOpdScorecard,
  renderEpssEvidenceMapMarkdown,
  renderOpdScorecardMarkdown,
  type OpdProfileInput,
} from "./scorecard.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const OPD_PROFILE_PATH = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-awal-23-opd-mempawah.json",
);
const SCORECARD_OUT = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/scorecard-mutu-data-23-opd-mempawah.md",
);
const EPSS_MAP_OUT = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/peta-eviden-38-indikator-epss-mempawah.md",
);

function main(): void {
  const args = process.argv.slice(2);
  const cmd = args[0] ?? "opd";

  if (cmd === "epss") {
    const map = buildEpssEvidenceMap(REPO_ROOT);
    if (args.includes("--json")) {
      process.stdout.write(JSON.stringify(map, null, 2) + "\n");
      return;
    }
    writeFileSync(EPSS_MAP_OUT, renderEpssEvidenceMapMarkdown(map), "utf-8");
    console.log(
      `Wrote peta-eviden-38-indikator-epss-mempawah.md (${map.totalIndicatorsMapped} indicators: ${map.siapCount} siap, ${map.parsialCount} parsial, ${map.belumCount} belum).`,
    );
    return;
  }

  const raw = JSON.parse(readFileSync(OPD_PROFILE_PATH, "utf-8")) as { opds: OpdProfileInput[] };
  let anomalies: SinAnomalySummary | undefined;
  if (!args.includes("--offline")) {
    try {
      anomalies = defaultSinRunner(["anomalies", "--limit", "500", "--json"]) as SinAnomalySummary;
    } catch {
      anomalies = undefined;
    }
  }
  const report = buildOpdScorecard(raw.opds, anomalies);
  if (args.includes("--json")) {
    process.stdout.write(JSON.stringify(report, null, 2) + "\n");
    return;
  }
  writeFileSync(SCORECARD_OUT, renderOpdScorecardMarkdown(report), "utf-8");
  console.log(
    `Wrote scorecard-mutu-data-23-opd-mempawah.md (${report.totalOpds} OPDs, avg score ${report.averageScore}/100, live anomalies=${anomalies?.total_flagged_rows ?? 0}).`,
  );
}

if (import.meta.main) {
  main();
}
