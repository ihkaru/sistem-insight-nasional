#!/usr/bin/env bun
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { defaultSinRunner, type SinAnomalySummary } from "../../shared/sin-client.ts";
import { reconcileClosedLoopLedger, type ClosedLoopLedger } from "./ledger.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const LEDGER_PATH = resolve(
  REPO_ROOT,
  "docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/closed-loop-ledger.json",
);

function main(): void {
  const args = process.argv.slice(2);
  const existing: ClosedLoopLedger | null = existsSync(LEDGER_PATH)
    ? (JSON.parse(readFileSync(LEDGER_PATH, "utf-8")) as ClosedLoopLedger)
    : null;
  const live = defaultSinRunner(["anomalies", "--limit", "1", "--json"]) as SinAnomalySummary;
  const updated = reconcileClosedLoopLedger(existing, live, "2026-12-06");
  if (args.includes("--json")) {
    process.stdout.write(JSON.stringify(updated, null, 2) + "\n");
    return;
  }
  writeFileSync(LEDGER_PATH, JSON.stringify(updated, null, 2) + "\n", "utf-8");
  console.log(
    `Wrote closed-loop-ledger.json (${updated.anomalyCohorts.length} anomaly cohorts tracked, ${updated.decisionUsages.length} forum usage records).`,
  );
}

if (import.meta.main) {
  main();
}
