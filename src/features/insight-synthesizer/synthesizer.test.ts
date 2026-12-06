import { describe, expect, test } from "bun:test";
import { renderInsightPackageMarkdown, synthesizeInsightPackage } from "./synthesizer.ts";

describe("insight-synthesizer (PH-0035)", () => {
  test("produces T1 non-causal executive & Lokus Emas insight packages with EPSS appendix", () => {
    const pkg = synthesizeInsightPackage({
      audience: "bpkad",
      generatedDate: "2026-12-06",
      doctorPassed: 29,
      doctorTotal: 29,
      totalObservations: 269047,
      rpjmdSummary: [
        {
          rpjmdId: "rpjmd.08",
          indicatorName: "Indeks Pembangunan Manusia",
          latestYear: 2026,
          latestValue: 71.49,
          unit: "Indeks",
          sourceLabel: "BPS WebAPI",
          flags: [],
        },
      ],
      pdrbMempawahQ1: { period: "2026 Triwulan I", adhbMiliar: 3604.96, adhkMiliar: 1770.29, yoyGrowthPct: 8.25 },
      topUmkmDesa: [{ name: "Sungai Pinyuh", kecamatan: "Sungai Pinyuh", usaha: 2500 }],
      filledDossierCount: 0,
    });
    expect(pkg.epistemicMode).toBe("T1_DESKRIPTIF_TANPA_KLAIM_SEBAB");
    expect(pkg.epssAppendix).toHaveLength(4);
    const md = renderInsightPackageMarkdown(pkg);
    expect(md).toContain("BPKAD");
    expect(md).toContain("8.25%");
    expect(md).toContain("20201");
  });
});
