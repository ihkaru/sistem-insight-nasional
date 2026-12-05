#!/usr/bin/env bun
import { basename } from "node:path";
import { readFileSync, writeFileSync } from "node:fs";
import { evaluateReleaseGate } from "./evaluate.ts";
import { renderReleaseGateMarkdown } from "./render.ts";

function argVal(args: string[], flag: string): string | undefined {
  const idx = args.indexOf(flag);
  return idx >= 0 && idx + 1 < args.length ? args[idx + 1] : undefined;
}

function main(): void {
  const args = process.argv.slice(2);
  if (args.includes("--help") || args.includes("-h")) {
    console.log(
      "Usage: bun run release:gate -- --file <path.csv> --opd <nama> [--title <judul>] [--area 6104] [--year 2025] [--ref-year 2026] [--status provisional|final|audited] [--survey] [--rse 14.2] [--estimate 4.74] [--ci-low 3.2] [--ci-high 6.3] [--json] [--out <file.md>]"
    );
    return;
  }

  const filePath = argVal(args, "--file");
  if (!filePath) {
    console.error("Error: wajib menyertakan --file <path.csv>");
    process.exit(2);
  }

  const csvText = readFileSync(filePath, "utf-8");
  const statusRaw = argVal(args, "--status") ?? "final";
  const releaseStatus =
    statusRaw === "provisional" || statusRaw === "audited" ? statusRaw : "final";
  const yearRaw = argVal(args, "--year");
  const refYearRaw = argVal(args, "--ref-year");
  const rseRaw = argVal(args, "--rse");
  const estRaw = argVal(args, "--estimate");
  const ciLowRaw = argVal(args, "--ci-low");
  const ciHighRaw = argVal(args, "--ci-high");

  const report = evaluateReleaseGate({
    opdName: argVal(args, "--opd") ?? "OPD Kabupaten Mempawah",
    datasetTitle: argVal(args, "--title") ?? basename(filePath),
    sourceFileName: basename(filePath),
    refArea: argVal(args, "--area") ?? "Kabupaten Mempawah (6104)",
    dataYear: yearRaw ? Number(yearRaw) : null,
    referenceYear: refYearRaw ? Number(refYearRaw) : 2026,
    releaseStatus,
    isSurveyData: args.includes("--survey") || rseRaw !== undefined,
    rsePct: rseRaw !== undefined ? Number(rseRaw) : null,
    estimateValue: estRaw !== undefined ? Number(estRaw) : null,
    ciLower: ciLowRaw !== undefined ? Number(ciLowRaw) : null,
    ciUpper: ciHighRaw !== undefined ? Number(ciHighRaw) : null,
    csvText,
  });

  const outPath = argVal(args, "--out");
  const output = args.includes("--json")
    ? JSON.stringify(report, null, 2) + "\n"
    : renderReleaseGateMarkdown(report);

  if (outPath) {
    writeFileSync(outPath, output, "utf-8");
    console.log(`Kartu kesiapan rilis ditulis ke ${outPath} (Grade ${report.reliabilityGrade}, ${report.decision})`);
  } else {
    process.stdout.write(output);
  }

  if (report.decision === "TUNDA_PERBAIKI") {
    process.exit(3);
  }
}

if (import.meta.main) {
  main();
}
