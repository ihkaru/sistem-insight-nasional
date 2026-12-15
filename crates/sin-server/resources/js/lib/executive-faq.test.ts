import { describe, expect, it } from "bun:test";
import { buildExecutiveFaqItems } from "./executive-faq";
import type { WelfareDashboardReport } from "./welfare-types";

function makeMockReport(): WelfareDashboardReport {
  return {
    generated_date: "2026-12-16",
    ref_area_name: "Kabupaten Mempawah (61.02 / 6104)",
    provenance_note: "PostgreSQL Live",
    headline_verdict: {
      status: "alert",
      status_label: "Waspada",
      title: "PDRB Naik, Belanja Warga Tertinggal",
      summary: "Ringkasan",
      decision_rule: "Aturan",
    },
    available_count: 35,
    gap_count: 6,
    meters: [
      {
        id: "m3",
        code: "M3",
        title: "Kualitas Kerja & Perlindungan Pekerja",
        subtitle: "Sakernas",
        status: "alert",
        status_label: "Informal 57,39%",
        takeaway: "Informal tinggi",
        metrics: [
          {
            label: "TPT & TPAK Resmi",
            value: "4,30% / 69,03%",
            period: "2026",
            source_label: "BPS Sakernas",
            scope_badge: "Kab. Mempawah",
            note: "TPT turun bersama TPAK",
          },
          {
            label: "Pekerja Formal vs Informal",
            value: "42,61% vs 57,39%",
            period: "2025",
            source_label: "BPS Sakernas",
            scope_badge: "Kab. Mempawah",
            note: "Formal 70.170",
          },
        ],
        missing_items: [],
      },
    ],
    enclave_series: [],
    quarterly_2026: [
      {
        period: "2026 Q3",
        pdrb_yoy_pct: 7.67,
        pkrt_yoy_pct: 4.65,
        pmtb_yoy_pct: 12.1,
        pkrt_share_pct: 52.74,
        pmtb_share_pct: 41.2,
        divergence_pp: 3.02,
      },
    ],
    quarterly_series: [],
    wallet_series: [],
    nutrition_series: [],
    poverty_series: [
      { year: "2026", p0_pct: 4.01, p1_index: 0.36, p2_index: 0.05, tpt_pct: 4.3, gk_ribu_rp: 522 },
    ],
    employment_breakdown: [],
    umk_benchmark: [],
    umk_history: [],
    village_disparity: [],
    indeks_desa_2025_kalbar: [],
    pbjt_comparison: [],
    umkm_sectors: [],
    laku_pandai_series: [],
    financing_summary: {
      kur_2023_miliar_rp: 0,
      kur_2023_debitur: 0,
      kur_2024_debitur: 0,
      kur_2025_debitur: 0,
      umi_2024_debitur: 0,
      umi_2025_debitur: 0,
      kum_peduli_2025_debitur: 0,
    },
    guardrail_series: [],
    distribusi_2026: [],
    sakernas_trend: [],
    jam_kerja_2024: {
      penuh_35plus_pct: 62.39,
      kurang_35_pct: 37.6,
      jam_15_34_pct: 28.29,
      jam_1_14_pct: 8.45,
      jam_sementara_0_pct: 0.86,
      pekerja_penuh_orang: 101704,
      pekerja_kurang_35_orang: 61310,
    },
    podes_2025: null,
    hunian_2026: null,
    gini_b40_kalbar_mar2026: null,
    kalbar_naker_upah_context: [],
    upah_kalbar_gender_2026: null,
    apbdes_mempawah: null,
    apbdes_history: [],
    sp2kp_monthly_series: [],
    dtsen_live: {
      versi_data: "5-1794222635",
      updated_date: "2026-11-09",
      period: "2026-11",
      villages_covered: 67,
      total_keluarga_mempawah: 5980,
      total_penduduk_mempawah: 20376,
      total_lansia_mempawah: 2528,
      total_disabilitas_mempawah: 108,
      vulnerability_highlights: [],
      priority_villages: [],
      all_villages: [],
    },
    traps: [],
    roadmap_gaps: [],
  };
}

describe("executive-faq builder", () => {
  it("builds 5 high-frequency Bapperida forum Q&As hydrated from live report", () => {
    const items = buildExecutiveFaqItems(makeMockReport());
    expect(items.length).toBe(5);
    const tpak = items.find((i) => i.id === "faq-tpak");
    const dtsen = items.find((i) => i.id === "faq-dtsen-update");
    const diff = items.find((i) => i.id === "faq-susenas-vs-dtsen");

    expect(tpak?.headline_answer).toContain("69,03%");
    expect(dtsen?.headline_answer).toContain("triwulan");
    expect(dtsen?.bullets.join(" ")).toContain("5-1794222635");
    expect(dtsen?.bullets.join(" ")).toContain("2026-11-09");
    expect(diff?.headline_answer).toContain("4,01%");
    expect(diff?.headline_answer).toContain("5.980");
    for (const item of items) {
      expect(item.source.trim().length).toBeGreaterThan(5);
    }
    const informalFaq = items.find((i) => i.id === "faq-tpt-informal");
    expect(informalFaq?.bullets.join(" ")).toContain("37,60%");
  });

  it("never throws when optional fields are null or missing", () => {
    const partial = makeMockReport();
    partial.jam_kerja_2024 = null;
    partial.dtsen_live = undefined;
    partial.poverty_series = [];
    partial.quarterly_2026 = [];
    const items = buildExecutiveFaqItems(partial);
    expect(items.length).toBe(5);
  });
});
