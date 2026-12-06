#!/usr/bin/env bun
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { evaluateSrnCompliance, renderSrnWatchMarkdown, type OpdReleaseEntry } from "./watcher.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const OPD_PATH = resolve(REPO_ROOT, "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-awal-23-opd-mempawah.json");
const OUT_MD = resolve(REPO_ROOT, "docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/pantauan-kepatuhan-srn-dan-jeda-rilis-23-opd.md");

function main(): void {
  const raw = JSON.parse(readFileSync(OPD_PATH, "utf-8")) as { opds: OpdReleaseEntry[] };
  const report = evaluateSrnCompliance(raw.opds, 2026);
  if (process.argv.includes("--json")) {
    process.stdout.write(JSON.stringify(report, null, 2) + "\n");
    return;
  }
  writeFileSync(OUT_MD, renderSrnWatchMarkdown(report), "utf-8");
  console.log(
    `Wrote pantauan-kepatuhan-srn-dan-jeda-rilis-23-opd.md (${report.counts.patuhSiapSrn} patuh, ${report.counts.peringatan} peringatan, ${report.counts.kritisTertinggal} kritis).`,
  );
}

if (import.meta.main) {
  main();
}
