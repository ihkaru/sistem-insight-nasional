#!/usr/bin/env bun
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { buildTrajectoryReport } from "./compute.ts";
import { renderTrajectoryMarkdown } from "./render.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const BRIDGE_PATH = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/peta-26-rpjmd-rkpd-renja-lppd-dssd.json"
);
const DECK_PATH = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/deck-model.json"
);
const DJPK_PATH = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.json"
);
const BPS_STRATEGIC_PATH = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.json"
);
const LIVE_BRIDGE_PATH = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/live-db-bridge.json"
);
const DEFAULT_OUT_MD = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/lintasan-26-target-rpjmd-dan-fiskal-mempawah.md"
);

function main(): void {
  const args = process.argv.slice(2);
  const cmd = args[0] ?? "report";
  const bridge = JSON.parse(readFileSync(BRIDGE_PATH, "utf-8"));
  const deck = JSON.parse(readFileSync(DECK_PATH, "utf-8"));
  const djpk = JSON.parse(readFileSync(DJPK_PATH, "utf-8"));
  const bpsStrategic = existsSync(BPS_STRATEGIC_PATH)
    ? JSON.parse(readFileSync(BPS_STRATEGIC_PATH, "utf-8"))
    : undefined;
  const liveBridge = existsSync(LIVE_BRIDGE_PATH)
    ? JSON.parse(readFileSync(LIVE_BRIDGE_PATH, "utf-8"))
    : undefined;

  const report = buildTrajectoryReport(bridge, deck, djpk, 2026, bpsStrategic, liveBridge);
  const md = renderTrajectoryMarkdown(report);

  if (cmd === "check") {
    if (!existsSync(DEFAULT_OUT_MD)) {
      console.error("Trajectory report missing; run `bun run trajectory:report`");
      process.exit(1);
    }
    const existing = readFileSync(DEFAULT_OUT_MD, "utf-8");
    if (existing !== md) {
      console.error("Trajectory report is stale; run `bun run trajectory:report`");
      process.exit(1);
    }
    console.log(
      `Trajectory report current (${report.counts.totalIndicators} indicators, ${report.counts.withVerifiedLatestData} with verified latest data).`
    );
    return;
  }

  if (args.includes("--json")) {
    process.stdout.write(JSON.stringify(report, null, 2) + "\n");
    return;
  }

  writeFileSync(DEFAULT_OUT_MD, md, "utf-8");
  console.log(
    `Wrote ${DEFAULT_OUT_MD} (${report.counts.totalIndicators} RPJMD targets: ${report.counts.tercapai} tercapai, ${report.counts.mendekati} mendekati, ${report.counts.perluPercepatan} perlu-percepatan, ${report.counts.belumAdaData} belum-ada-data)`
  );
}

if (import.meta.main) {
  main();
}
