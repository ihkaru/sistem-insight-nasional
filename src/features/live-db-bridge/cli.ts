#!/usr/bin/env bun
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { defaultSinRunner } from "../../shared/sin-client.ts";
import { buildLiveBridgeSnapshot } from "./bridge.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const DEFAULT_OUT = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/live-db-bridge.json",
);

function main(): void {
  const args = process.argv.slice(2);
  const cmd = args[0] ?? "sync";
  if (cmd === "check") {
    if (!existsSync(DEFAULT_OUT)) {
      console.error("live-db-bridge.json missing; run `bun run bridge:sync`");
      process.exit(1);
    }
    const snap = JSON.parse(readFileSync(DEFAULT_OUT, "utf-8"));
    console.log(
      `Live DB bridge OK: ${snap.rpjmdRealizations?.length ?? 0} RPJMD realizations, ${snap.pdrbLatestQuarter?.rows?.length ?? 0} PDRB areas (${snap.pdrbLatestQuarter?.period}), doctor ${snap.doctorSummary?.passedChecks}/${snap.doctorSummary?.totalChecks}.`,
    );
    return;
  }

  const snap = buildLiveBridgeSnapshot(defaultSinRunner);
  if (args.includes("--json")) {
    process.stdout.write(JSON.stringify(snap, null, 2) + "\n");
    return;
  }
  writeFileSync(DEFAULT_OUT, JSON.stringify(snap, null, 2) + "\n", "utf-8");
  console.log(
    `Wrote live-db-bridge.json (${snap.rpjmdRealizations.length} RPJMD realizations, ${snap.pdrbLatestQuarter.rows.length} PDRB areas, doctor ${snap.doctorSummary.passedChecks}/${snap.doctorSummary.totalChecks}).`,
  );
}

if (import.meta.main) {
  main();
}
