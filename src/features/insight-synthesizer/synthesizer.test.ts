import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import {
  AUDIENCE_PROCESS_BINDINGS,
  type InsightAudience,
  renderInsightPackageMarkdown,
  synthesizeInsightPackage,
} from "./synthesizer.ts";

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

  test("covers all 6 pilot audiences with audience-specific actions and EPSS appendix", () => {
    const audiences: InsightAudience[] = [
      "pimpinan",
      "bpkad",
      "dpmptsp",
      "dinkes",
      "naker-sosial",
      "infrastruktur-pangan",
    ];
    for (const audience of audiences) {
      const pkg = synthesizeInsightPackage({
        audience,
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
            flags: ["panel_attrition_partial_release"],
          },
        ],
        pdrbMempawahQ1: { period: "2026 Triwulan I", adhbMiliar: 3604.96, adhkMiliar: 1770.29, yoyGrowthPct: 8.25 },
        topUmkmDesa: [{ name: "Sungai Pinyuh", kecamatan: "Sungai Pinyuh", usaha: 2500 }],
        filledDossierCount: 0,
      });
      expect(pkg.epistemicMode).toBe("T1_DESKRIPTIF_TANPA_KLAIM_SEBAB");
      expect(pkg.headlineFindings.length).toBeGreaterThanOrEqual(2);
      expect(pkg.recommendedActions.length).toBeGreaterThanOrEqual(2);
      expect(pkg.caveatsAndGuardrails.length).toBeGreaterThanOrEqual(2);
      expect(pkg.epssAppendix).toHaveLength(4);
      expect(pkg.processBinding.workflowIds.length).toBeGreaterThanOrEqual(1);
      const md = renderInsightPackageMarkdown(pkg);
      expect(md).toContain("Batasan Metodologi & Pagar Kejujuran");
      expect(md).toContain("Lampiran Otomatis Bukti Dukung EPSS");
      expect(md).toContain("Penyelarasan Proses Bisnis & Celah Konteks");
    }
  });

  test("binds all audiences cleanly to verified mempawah-decision-workflows IDs", () => {
    const raw = readFileSync(
      resolve(process.cwd(), "architecture/processes/mempawah-decision-workflows.json"),
      "utf8",
    );
    const json = JSON.parse(raw) as { workflows: Array<{ id: string }> };
    const validIds = new Set(json.workflows.map((w) => w.id));
    for (const binding of Object.values(AUDIENCE_PROCESS_BINDINGS)) {
      for (const wfId of binding.workflowIds) {
        expect(validIds.has(wfId)).toBe(true);
      }
    }
  });
});
