#!/usr/bin/env bun
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import {
  buildSpatialMicroTargetingReport,
  renderSpatialMicroTargetingMarkdown,
  type WilkerstatKecamatan,
  type WilkerstatVillage,
} from "./targeting.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const WILKERSTAT_PATH = resolve(
  REPO_ROOT,
  "docs/references/04-desa-kelurahan/61.02-mempawah/profil-67-desa-dan-9-kecamatan-mempawah.json",
);
const OUT_MD = resolve(
  REPO_ROOT,
  "docs/references/04-desa-kelurahan/61.02-mempawah/peta-prioritas-intervensi-mikro-mempawah.md",
);

function main(): void {
  const raw = JSON.parse(readFileSync(WILKERSTAT_PATH, "utf-8")) as {
    kecamatan: WilkerstatKecamatan[];
    villages: WilkerstatVillage[];
  };
  const report = buildSpatialMicroTargetingReport(raw);
  if (process.argv.includes("--json")) {
    process.stdout.write(JSON.stringify(report, null, 2) + "\n");
    return;
  }
  writeFileSync(OUT_MD, renderSpatialMicroTargetingMarkdown(report), "utf-8");
  console.log(
    `Wrote peta-prioritas-intervensi-mikro-mempawah.md (${report.totals.kecamatan} kec, ${report.totals.desaKelurahan} desa, ${report.totals.usaha} usaha).`,
  );
}

if (import.meta.main) {
  main();
}
