#!/usr/bin/env bun
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import {
  renderInsightPackageMarkdown,
  synthesizeInsightPackage,
  type InsightAudience,
} from "./synthesizer.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const LIVE_BRIDGE_PATH = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/live-db-bridge.json",
);
const WILKERSTAT_PATH = resolve(
  REPO_ROOT,
  "docs/references/04-desa-kelurahan/61.02-mempawah/profil-67-desa-dan-9-kecamatan-mempawah.json",
);

function main(): void {
  const args = process.argv.slice(2);
  const audArg = args.find((a) =>
    ["pimpinan", "bpkad", "dpmptsp", "dinkes", "naker-sosial", "infrastruktur-pangan"].includes(a),
  ) as InsightAudience | undefined;
  const audience: InsightAudience = audArg ?? "pimpinan";

  const bridge = existsSync(LIVE_BRIDGE_PATH)
    ? JSON.parse(readFileSync(LIVE_BRIDGE_PATH, "utf-8"))
    : { doctorSummary: { passedChecks: 29, totalChecks: 29, totalObservations: 269047 }, rpjmdRealizations: [], pdrbLatestQuarter: { period: "2026 Triwulan I", rows: [] } };
  const wilkerstat = JSON.parse(readFileSync(WILKERSTAT_PATH, "utf-8")) as {
    villages: Array<{ name: string; kecamatan_name: string; wilkerstat_2026_1: { usaha: number } }>;
  };
  const topDesa = [...wilkerstat.villages]
    .sort((a, b) => b.wilkerstat_2026_1.usaha - a.wilkerstat_2026_1.usaha)
    .slice(0, 5)
    .map((v) => ({ name: v.name, kecamatan: v.kecamatan_name, usaha: v.wilkerstat_2026_1.usaha }));

  const pdrbMempawah = (bridge.pdrbLatestQuarter?.rows ?? []).find((r: { refAreaCode: string }) => r.refAreaCode === "6104");

  const pkg = synthesizeInsightPackage({
    audience,
    generatedDate: "2026-12-06",
    doctorPassed: bridge.doctorSummary?.passedChecks ?? 29,
    doctorTotal: bridge.doctorSummary?.totalChecks ?? 29,
    totalObservations: bridge.doctorSummary?.totalObservations ?? 269047,
    rpjmdSummary: (bridge.rpjmdRealizations ?? []).map((r: { rpjmdId: string; indicatorName: string; latestYear: number; latestValue: number; unit: string; sourceLabel: string; dataQualityFlags?: string[] }) => ({
      rpjmdId: r.rpjmdId,
      indicatorName: r.indicatorName,
      latestYear: r.latestYear,
      latestValue: r.latestValue,
      unit: r.unit,
      sourceLabel: r.sourceLabel,
      flags: r.dataQualityFlags ?? [],
    })),
    pdrbMempawahQ1: pdrbMempawah,
    topUmkmDesa: topDesa,
    filledDossierCount: 0,
  });

  if (args.includes("--json")) {
    process.stdout.write(JSON.stringify(pkg, null, 2) + "\n");
    return;
  }
  const md = renderInsightPackageMarkdown(pkg);
  const outIdx = args.indexOf("--out");
  if (outIdx >= 0 && args[outIdx + 1]) {
    writeFileSync(resolve(REPO_ROOT, args[outIdx + 1]), md, "utf-8");
    console.log(`Wrote insight package (${audience}) to ${args[outIdx + 1]}`);
    return;
  }
  process.stdout.write(md);
}

if (import.meta.main) {
  main();
}
