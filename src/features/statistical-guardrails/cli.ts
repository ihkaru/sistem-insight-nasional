#!/usr/bin/env bun
import { evaluateStatisticalGuardrails, type GuardrailObservation } from "./guardrails.ts";

/** CLI entrypoint (`bun run guardrails:eval`) running the built-in golden evaluation scenarios. */
const GOLDEN_SCENARIOS: Array<{
  id: string;
  description: string;
  expectBlocked: boolean;
  input: Parameters<typeof evaluateStatisticalGuardrails>[0];
}> = [
  {
    id: "GE-01-clean-pdrb-q1-2026",
    description: "PDRB Q1 2026 Mempawah ADHK bersih + narasi deskriptif (harus LULUS)",
    expectBlocked: false,
    input: {
      observations: [
        {
          indicatorId: "bps.6100.v443",
          refAreaCode: "6104",
          timePeriod: "2026 Triwulan I",
          obsValue: 1770.29,
          unit: "Miliar Rupiah",
          facets: { price_basis: "ADHK", frequency: "quarterly", methodology_series: "Seri_2010" },
          dataQualityFlags: [],
        },
      ],
      narrative: "PDRB ADHK Kabupaten Mempawah pada Triwulan I 2026 tercatat Rp 1.770,29 miliar dengan pertumbuhan 8,25% y-on-y.",
      dossierStatus: "kerangka",
    },
  },
  {
    id: "GE-02-mixed-adhb-adhk",
    description: "Percobaan mencampur ADHB & ADHK dalam 1 agregasi (harus DIBLOKIR)",
    expectBlocked: true,
    input: {
      observations: [
        { indicatorId: "bps.6100.v443", refAreaCode: "6104", timePeriod: "2026 Triwulan I", obsValue: 3604.96, unit: "Miliar Rupiah", facets: { price_basis: "ADHB" } },
        { indicatorId: "bps.6100.v443", refAreaCode: "6104", timePeriod: "2026 Triwulan I", obsValue: 1770.29, unit: "Miliar Rupiah", facets: { price_basis: "ADHK" } },
      ],
    },
  },
  {
    id: "GE-03-rse-gt-50-suppress",
    description: "Estimasi survei kabupaten dengan RSE 58% > 50% (harus DIBLOKIR/NA)",
    expectBlocked: true,
    input: {
      observations: [
        { indicatorId: "bps.tpt", refAreaCode: "6104", timePeriod: "2026", obsValue: 4.3, unit: "Persen", rsePct: 58.2 },
      ],
    },
  },
  {
    id: "GE-04-causal-overclaim-on-kerangka",
    description: "Klaim sebab-akibat saat dosier masih kerangka (harus DIBLOKIR EA-10/RISK-07)",
    expectBlocked: true,
    input: {
      observations: [{ indicatorId: "bps.miskin", refAreaCode: "6104", timePeriod: "2026", obsValue: 4.01, unit: "Persen" }],
      narrative: "Penurunan kemiskinan ke 4,01% disebabkan oleh keberhasilan program bantuan X.",
      hasCausalDesign: false,
      dossierStatus: "kerangka",
    },
  },
  {
    id: "GE-05-panel-attrition-ranking-block",
    description: "Ranking lintas wilayah pada periode rilis parsial panel_attrition (harus DIBLOKIR)",
    expectBlocked: true,
    input: {
      observations: [
        { indicatorId: "bps.ipm", refAreaCode: "6104", timePeriod: "2026", obsValue: 71.49, unit: "Indeks", dataQualityFlags: ["panel_attrition_partial_release"] },
      ],
      isCrossRegionRanking: true,
    },
  },
  {
    id: "GE-06-revision-asymmetry-warning",
    description: "PDRB 2025 TW IV membawa flag revision_vintage_asymmetry (harus WARN + disclaimer)",
    expectBlocked: false,
    input: {
      observations: [
        { indicatorId: "bps.6100.v445", refAreaCode: "6104", timePeriod: "2025 Triwulan IV", obsValue: 8.24, unit: "Persen", dataQualityFlags: ["revision_vintage_asymmetry"] },
      ],
    },
  },
  {
    id: "GE-07-child-gt-parent-corrupt-block",
    description: "Kecamatan 9,9 miliar KTP melampaui Kabupaten 95.586 (harus DIBLOKIR)",
    expectBlocked: true,
    input: {
      observations: [
        { indicatorId: "bps.6104.v385", refAreaCode: "6104080", timePeriod: "2020", obsValue: 9926969223, unit: "Orang", dataQualityFlags: ["child_exceeds_parent_additive"] } as GuardrailObservation,
      ],
    },
  },
];

function main(): void {
  const results = GOLDEN_SCENARIOS.map((s) => {
    const verdict = evaluateStatisticalGuardrails(s.input);
    const ok = verdict.blocked === s.expectBlocked;
    return { id: s.id, ok, expectBlocked: s.expectBlocked, actualBlocked: verdict.blocked, violations: verdict.violations.length };
  });
  const failed = results.filter((r) => !r.ok);
  if (process.argv.includes("--json")) {
    process.stdout.write(JSON.stringify({ total: results.length, passed: results.length - failed.length, results }, null, 2) + "\n");
  } else {
    console.log(`Statistical Guardrails Golden Eval Suite (PH-0034): ${results.length - failed.length}/${results.length} PASS`);
    for (const r of results) {
      console.log(`  [${r.ok ? "PASS" : "FAIL"}] ${r.id} (blocked=${r.actualBlocked}, violations=${r.violations})`);
    }
  }
  if (failed.length > 0) process.exit(1);
}

if (import.meta.main) {
  main();
}
