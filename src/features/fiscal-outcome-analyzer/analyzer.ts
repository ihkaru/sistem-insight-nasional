/**
 * Vertical Slice: fiscal-outcome-analyzer (PH-0035D)
 * Descriptively aligns Mempawah APBD/TKDD fiscal capacity (SIKD DJPK 2020-2026) against
 * RPJMD target gaps and DSSD completeness by urusan — directly supporting Lokus Emas #1 BPKAD (PH-0037)
 * under strict RISK-07 anti-causal guardrails.
 */

export interface DjpkSeriesRow {
  year: number;
  pad_realisasi_rp?: number | null;
  pendapatan_realisasi_rp?: number | null;
  belanja_realisasi_rp?: number | null;
  tkdd_portal_total_anggaran_rp?: number | null;
  dana_desa_anggaran_rp?: number | null;
  ratios_pct?: {
    porsi_belanja_modal_dari_belanja_realisasi?: number | null;
    porsi_belanja_modal_dari_belanja_anggaran?: number | null;
    porsi_belanja_pegawai_dari_belanja_anggaran?: number | null;
  };
}

export interface FiscalOutcomeAlignmentReport {
  schemaVersion: "1.0.0";
  phaseId: "PH-0035D";
  lokusTarget: "BPKAD Kabupaten Mempawah (Lokus Emas EPSS 2028)";
  fiscalSignals: {
    pad2020Miliar: number | null;
    pad2025Miliar: number | null;
    padGrowthPct: number | null;
    tkdd2025Miliar: number | null;
    tkdd2026Miliar: number | null;
    tkddDeltaPct: number | null;
    danaDesa2025Miliar: number | null;
    danaDesa2026Miliar: number | null;
    danaDesaDeltaPct: number | null;
    belanjaModal2025Pct: number | null;
    belanjaModal2026PaguPct: number | null;
    belanjaPegawai2026PaguPct: number | null;
  };
  bpkadDataHealth: {
    bankOnedaLatestYear: number | null;
    dssdFillPct: number;
    rpjmdIpKdVerified: boolean;
    gaps: string[];
  };
  efficiencyFocusAreas: string[];
  antiCausalGuardrail: string;
}

function toMiliar(rp: number | null | undefined): number | null {
  if (rp === null || rp === undefined || !Number.isFinite(rp)) return null;
  return Math.round((rp / 1e9) * 100) / 100;
}

function pctDelta(a: number | null, b: number | null): number | null {
  if (a === null || b === null || a === 0) return null;
  return Math.round(((b - a) / a) * 1000) / 10;
}

export function buildFiscalOutcomeAlignment(params: {
  djpkSeries: DjpkSeriesRow[];
  bpkadProfile?: {
    year_range_profiled?: number[];
    dssd_indicators_total?: number;
    dssd_indicators_non_zero?: number;
  };
  rpjmdLiveIds: string[];
}): FiscalOutcomeAlignmentReport {
  const byYr = new Map(params.djpkSeries.map((r) => [r.year, r]));
  const y2020 = byYr.get(2020);
  const y2025 = byYr.get(2025);
  const y2026 = byYr.get(2026);

  const pad2020 = toMiliar(y2020?.pad_realisasi_rp);
  const pad2025 = toMiliar(y2025?.pad_realisasi_rp);
  const tkdd2025 = toMiliar(y2025?.tkdd_portal_total_anggaran_rp);
  const tkdd2026 = toMiliar(y2026?.tkdd_portal_total_anggaran_rp);
  const dd2025 = toMiliar(y2025?.dana_desa_anggaran_rp);
  const dd2026 = toMiliar(y2026?.dana_desa_anggaran_rp);

  const latestBpkadYr =
    params.bpkadProfile?.year_range_profiled && params.bpkadProfile.year_range_profiled.length >= 2
      ? params.bpkadProfile.year_range_profiled[1]
      : null;
  const dssdTot = params.bpkadProfile?.dssd_indicators_total ?? 0;
  const dssdNz = params.bpkadProfile?.dssd_indicators_non_zero ?? 0;
  const dssdFillPct = dssdTot > 0 ? Math.round((dssdNz / dssdTot) * 1000) / 10 : 0;
  const rpjmdIpKdVerified = params.rpjmdLiveIds.includes("rpjmd.04");

  const gaps: string[] = [];
  if (latestBpkadYr === null || latestBpkadYr <= 2023) {
    gaps.push(`Publikasi BPKAD di Bank Oneda terhenti pada ${latestBpkadYr ?? "tidak tercatat"} (jeda >=3 tahun — fokus EPSS 20301/20302).`);
  }
  if (!rpjmdIpKdVerified) {
    gaps.push("Indikator RPJMD `rpjmd.04` (Indeks Pengelolaan Keuangan Daerah / IPKD) belum terpublikasi terbuka di Bank Oneda/DSSD.");
  }
  if (dssdTot > 0 && dssdFillPct < 60) {
    gaps.push(`Keterisian DSSD urusan keuangan BPKAD masih ${dssdFillPct}% (${dssdNz}/${dssdTot}).`);
  }

  const efficiencyFocusAreas: string[] = [
    `Ruang fiskal 2026 menyempit: pagu TKDD bergeser ${pctDelta(tkdd2025, tkdd2026) ?? "-"}% (${tkdd2025 ?? "-"} M -> ${tkdd2026 ?? "-"} M) dan Dana Desa ${pctDelta(dd2025, dd2026) ?? "-"}% — menuntut penajaman sasaran berbasis data desa/kecamatan (PH-0035C).`,
    `Struktur belanja 2026: porsi Belanja Pegawai ${y2026?.ratios_pct?.porsi_belanja_pegawai_dari_belanja_anggaran ?? "-"}% vs Belanja Modal ${y2026?.ratios_pct?.porsi_belanja_modal_dari_belanja_anggaran ?? "-"}% — perlu penyandingan berkala dengan capaian jalan mantap (rpjmd.17), stunting (rpjmd.10), dan RLS (rpjmd.11).`,
    "Gunakan nama historis 'Kab. Pontianak' (kode pemda 14/05) saat menarik otomatis SIKD DJPK hingga Kemenkeu menyelaraskan nomenklatur Mempawah (DJPK-Q1).",
  ];

  return {
    schemaVersion: "1.0.0",
    phaseId: "PH-0035D",
    lokusTarget: "BPKAD Kabupaten Mempawah (Lokus Emas EPSS 2028)",
    fiscalSignals: {
      pad2020Miliar: pad2020,
      pad2025Miliar: pad2025,
      padGrowthPct: pctDelta(pad2020, pad2025),
      tkdd2025Miliar: tkdd2025,
      tkdd2026Miliar: tkdd2026,
      tkddDeltaPct: pctDelta(tkdd2025, tkdd2026),
      danaDesa2025Miliar: dd2025,
      danaDesa2026Miliar: dd2026,
      danaDesaDeltaPct: pctDelta(dd2025, dd2026),
      belanjaModal2025Pct: y2025?.ratios_pct?.porsi_belanja_modal_dari_belanja_realisasi ?? null,
      belanjaModal2026PaguPct: y2026?.ratios_pct?.porsi_belanja_modal_dari_belanja_anggaran ?? null,
      belanjaPegawai2026PaguPct: y2026?.ratios_pct?.porsi_belanja_pegawai_dari_belanja_anggaran ?? null,
    },
    bpkadDataHealth: {
      bankOnedaLatestYear: latestBpkadYr,
      dssdFillPct,
      rpjmdIpKdVerified,
      gaps,
    },
    efficiencyFocusAreas,
    antiCausalGuardrail:
      "RISK-07: Penyandingan struktur APBD terhadap capaian RPJMD bersifat deskriptif untuk orientasi penajaman anggaran, bukan bukti hubungan kausal satu-ke-satu antarpos belanja dan indikator makro.",
  };
}

export function renderFiscalAlignmentMarkdown(r: FiscalOutcomeAlignmentReport): string {
  const f = r.fiscalSignals;
  const lines = [
    "# Ringkasan Penyelarasan Kapasitas Fiskal APBD vs Target RPJMD (Bahan Pilot BPKAD — `PH-0035D`)",
    "",
    `> **Lokus:** ${r.lokusTarget}. ${r.antiCausalGuardrail}`,
    "",
    "## 1. Indikator Struktur Fiskal SIKD DJPK (2020–2026)",
    "",
    "| Indikator Fiskal | Nilai Pembanding | Nilai Terbaru | Perubahan |",
    "|---|---:|---:|---:|",
    `| Realisasi PAD (2020 -> 2025) | Rp ${f.pad2020Miliar ?? "-"} M | Rp ${f.pad2025Miliar ?? "-"} M | ${f.padGrowthPct !== null ? `${f.padGrowthPct > 0 ? "+" : ""}${f.padGrowthPct}%` : "-"} |`,
    `| Pagu TKDD (2025 -> 2026) | Rp ${f.tkdd2025Miliar ?? "-"} M | Rp ${f.tkdd2026Miliar ?? "-"} M | ${f.tkddDeltaPct !== null ? `${f.tkddDeltaPct}%` : "-"} |`,
    `| Pagu Dana Desa (2025 -> 2026) | Rp ${f.danaDesa2025Miliar ?? "-"} M | Rp ${f.danaDesa2026Miliar ?? "-"} M | ${f.danaDesaDeltaPct !== null ? `${f.danaDesaDeltaPct}%` : "-"} |`,
    `| Porsi Belanja Modal (Real 2025 -> Pagu 2026) | ${f.belanjaModal2025Pct ?? "-"}% | ${f.belanjaModal2026PaguPct ?? "-"}% | - |`,
    `| Porsi Belanja Pegawai (Pagu 2026) | - | ${f.belanjaPegawai2026PaguPct ?? "-"}% | - |`,
    "",
    "## 2. Fokus Efisiensi & Penajaman Sasaran",
    "",
    ...r.efficiencyFocusAreas.map((s) => `- ${s}`),
    "",
    "## 3. Temuan Kualitas Data BPKAD (Umpan Balik EPSS 2028)",
    "",
    ...r.bpkadDataHealth.gaps.map((g) => `- ${g}`),
    "",
  ];
  return lines.join("\n");
}
