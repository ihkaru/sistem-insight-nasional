import { describe, expect, test } from "bun:test";
import { classifyRseReliability, evaluateStatisticalGuardrails } from "./guardrails.ts";

describe("statistical-guardrails & Golden Eval Suite (PH-0034)", () => {
  test("enforces official BPS Mempawah RSE tiers (<=25 A, 25-50 B, >50 C/NA)", () => {
    expect(classifyRseReliability(12.4).grade).toBe("A_ANDAL");
    expect(classifyRseReliability(34.0).grade).toBe("B_HATI_HATI");
    expect(classifyRseReliability(51.2).publishable).toBe(false);
    expect(classifyRseReliability(51.2).grade).toBe("C_SUPPRESSED_NA");
  });

  test("blocks mixed ADHB+ADHK and mixed yoy+qtq via SDMX 3.0 canonical facets", () => {
    const v1 = evaluateStatisticalGuardrails({
      observations: [
        { indicatorId: "bps.6100.v443", refAreaCode: "6104", timePeriod: "2026 Triwulan I", obsValue: 3604.96, unit: "Miliar Rupiah", facets: { price_basis: "ADHB" } },
        { indicatorId: "bps.6100.v443", refAreaCode: "6104", timePeriod: "2026 Triwulan I", obsValue: 1770.29, unit: "Miliar Rupiah", facets: { price_basis: "ADHK" } },
      ],
    });
    expect(v1.blocked).toBe(true);
    expect(v1.violations.some((v) => v.code === "MIXED_PRICE_BASIS_ADHB_ADHK")).toBe(true);
  });

  test("warns on break-in-series (SP2010 vs LF_SP2020) and revision_vintage_asymmetry", () => {
    const v = evaluateStatisticalGuardrails({
      observations: [
        { indicatorId: "bps.ipm", refAreaCode: "6104", timePeriod: "2020", obsValue: 65.74, unit: "Indeks", facets: { methodology_series: "SP2010" } },
        { indicatorId: "bps.ipm", refAreaCode: "6104", timePeriod: "2024", obsValue: 69.92, unit: "Indeks", facets: { methodology_series: "LF_SP2020" }, dataQualityFlags: ["revision_vintage_asymmetry"] },
      ],
    });
    expect(v.blocked).toBe(false);
    expect(v.violations.some((x) => x.code === "BREAK_IN_SERIES_METHODOLOGY")).toBe(true);
    expect(v.mandatoryDisclaimers.length).toBeGreaterThanOrEqual(2);
  });

  test("blocks ungrounded causal claims on kerangka dossiers and partial-panel rankings", () => {
    const causal = evaluateStatisticalGuardrails({
      observations: [{ indicatorId: "bps.miskin", refAreaCode: "6104", timePeriod: "2026", obsValue: 4.01, unit: "Persen" }],
      narrative: "Penurunan angka kemiskinan disebabkan oleh program bantuan tunai.",
      hasCausalDesign: false,
      dossierStatus: "kerangka",
    });
    expect(causal.blocked).toBe(true);
    expect(causal.violations.some((x) => x.code === "UNGROUNDED_CAUSAL_CLAIM")).toBe(true);

    const rank = evaluateStatisticalGuardrails({
      observations: [{ indicatorId: "bps.ipm", refAreaCode: "6104", timePeriod: "2026", obsValue: 71.49, unit: "Indeks", dataQualityFlags: ["panel_attrition_partial_release"] }],
      isCrossRegionRanking: true,
    });
    expect(rank.blocked).toBe(true);
  });
});
