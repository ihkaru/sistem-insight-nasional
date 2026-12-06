#!/usr/bin/env bun
import { resolve } from "node:path";
import { buildExpertContextIndex, resolveContextForQuery } from "./resolver.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const DOSIER_DIR = resolve(REPO_ROOT, "docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator");
const PAKAR_DIR = resolve(REPO_ROOT, "docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan");

function main(): void {
  const args = process.argv.slice(2);
  const idx = buildExpertContextIndex(DOSIER_DIR, PAKAR_DIR);
  const qIdx = args.indexOf("--query");
  if (qIdx >= 0 && args[qIdx + 1]) {
    const found = resolveContextForQuery(idx, args[qIdx + 1]);
    process.stdout.write(JSON.stringify(found, null, 2) + "\n");
    return;
  }
  if (args.includes("--json")) {
    process.stdout.write(JSON.stringify(idx, null, 2) + "\n");
    return;
  }
  console.log(
    `Expert Context Resolver (PH-0033): ${idx.totalDossiers} dossiers indexed (${idx.filledDossiers} terisi, ${idx.skeletonDossiers} kerangka), ${idx.fieldExpertDocs.length} field-expert reference docs.`,
  );
}

if (import.meta.main) {
  main();
}
