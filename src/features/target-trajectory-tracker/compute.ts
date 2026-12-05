import type {
  FiscalCapacityContext,
  IndicatorTrajectory,
  TargetBound,
  TargetStatus,
  TrajectoryReport,
} from "./types.ts";

const LOWER_IS_BETTER_IDS = new Set([
  "rpjmd.10", // Prevalensi Stunting
  "rpjmd.22", // Rasio Gini
  "rpjmd.25", // Tingkat Kemiskinan
  "rpjmd.26", // Tingkat Pengangguran Terbuka
]);

const DECK_ID_BY_RPJMD: Record<string, string> = {
  "rpjmd.08": "ipm",
  "rpjmd.21": "lpe",
  "rpjmd.22": "gini",
  "rpjmd.25": "miskin",
  "rpjmd.26": "tpt",
};

export function parseTargetBound(raw: string): TargetBound {
  const clean = raw.trim().replace(/–|—/g, "-");
  const rangeMatch = clean.match(/^(-?\d+(?:\.\d+)?)\s*-\s*(-?\d+(?:\.\d+)?)$/);
  if (rangeMatch) {
    const low = Number(rangeMatch[1]);
    const high = Number(rangeMatch[2]);
    return { raw: clean, low, high, isRange: true };
  }
  const num = Number(clean.replace(",", "."));
  return { raw: clean, low: num, high: num, isRange: false };
}

function round4(n: number): number {
  return Math.round(n * 10000) / 10000;
}

/**
 * Signed performance margin against target:
 *   >= 0 => meets or exceeds target
 *   <  0 => shortfall from target
 */
export function computeMarginAgainstTarget(
  actual: number,
  target: TargetBound,
  higherIsBetter: boolean
): number {
  if (higherIsBetter) {
    return round4(actual - target.low);
  }
  return round4(target.high - actual);
}

/**
 * Required annual linear change from `latestValue` at `latestYear` to reach `target` at `targetYear`.
 * Returns 0 if already at or better than target.
 */
export function computeRequiredAnnualPace(
  latestValue: number,
  latestYear: number,
  target: TargetBound,
  targetYear: number,
  higherIsBetter: boolean
): number | null {
  const span = targetYear - latestYear;
  if (span <= 0) return null;
  const margin = computeMarginAgainstTarget(latestValue, target, higherIsBetter);
  if (margin >= 0) return 0;
  const anchor = higherIsBetter ? target.low : target.high;
  return round4((anchor - latestValue) / span);
}

export function classifyStatus(
  actual: number | null,
  target: TargetBound | null,
  higherIsBetter: boolean
): TargetStatus {
  if (actual === null || target === null) return "belum-ada-data";
  const margin = computeMarginAgainstTarget(actual, target, higherIsBetter);
  if (margin >= 0) return "tercapai";
  const scale = Math.max(Math.abs(target.low), 0.1);
  const relativeShortfall = Math.abs(margin) / scale;
  return relativeShortfall <= 0.05 ? "mendekati" : "perlu-percepatan";
}

interface RpjmdBridgeFile {
  mappings: Array<{
    rpjmd_id: string;
    misi: number;
    indicator_name: string;
    unit: string;
    targets: Record<string, string>;
    priority_wave1_dossier: boolean;
    rkpd_renja_slot: string;
    lppd_lkpj_slot: string;
    primary_data_source: string;
  }>;
}

interface DeckModelFile {
  indicators?: Array<{
    id: string;
    series?: Array<{ year: number; value: number }>;
    caveats?: string[];
  }>;
}

interface DjpkFiscalFile {
  ref_area?: { djpk_sikd_labels_by_year?: Record<string, string> };
  summary_series_2020_2026?: Array<{
    year: number;
    pad_realisasi_rp?: number | null;
    tkdd_portal_total_anggaran_rp?: number | null;
    dana_desa_anggaran_rp?: number | null;
    ratios_pct?: {
      porsi_belanja_modal_dari_belanja_realisasi?: number | null;
      porsi_belanja_modal_dari_belanja_anggaran?: number | null;
      porsi_belanja_pegawai_dari_belanja_anggaran?: number | null;
    };
  }>;
}

function toMiliar(rp: number | null | undefined): number | null {
  if (rp === null || rp === undefined) return null;
  return Math.round((rp / 1e9) * 100) / 100;
}

function pctChange(fromVal: number | null, toVal: number | null): number | null {
  if (fromVal === null || toVal === null || fromVal === 0) return null;
  return Math.round(((toVal - fromVal) / fromVal) * 1000) / 10;
}

export function buildTrajectoryReport(
  bridge: RpjmdBridgeFile,
  deckModel: DeckModelFile,
  djpk: DjpkFiscalFile,
  referenceYear = 2026
): TrajectoryReport {
  const deckById = new Map(
    (deckModel.indicators ?? []).map((ind) => [ind.id, ind])
  );

  const indicators: IndicatorTrajectory[] = bridge.mappings.map((m) => {
    const higherIsBetter = !LOWER_IS_BETTER_IDS.has(m.rpjmd_id);
    const t2027 = parseTargetBound(m.targets["2027"]);
    const t2029 = parseTargetBound(m.targets["2029"]);
    const t2030 = parseTargetBound(m.targets["2030"]);

    const deckKey = DECK_ID_BY_RPJMD[m.rpjmd_id];
    const deckInd = deckKey ? deckById.get(deckKey) : undefined;
    const series = deckInd?.series ?? [];
    const latestPoint = series.length > 0 ? series[series.length - 1] : null;
    const latestYear = latestPoint ? latestPoint.year : null;
    const latestValue = latestPoint ? latestPoint.value : null;

    // Pick target year closest to latestYear (2025 baseline if latestYear <= 2025)
    let targetAtLatest: TargetBound | null = null;
    if (latestYear !== null) {
      const lookupYear = latestYear < 2025 ? "2025" : String(Math.min(latestYear, 2030));
      if (m.targets[lookupYear]) {
        targetAtLatest = parseTargetBound(m.targets[lookupYear]);
      }
    }

    const gap =
      latestValue !== null && targetAtLatest !== null
        ? computeMarginAgainstTarget(latestValue, targetAtLatest, higherIsBetter)
        : null;
    const pace2027 =
      latestValue !== null && latestYear !== null
        ? computeRequiredAnnualPace(latestValue, latestYear, t2027, 2027, higherIsBetter)
        : null;
    const pace2029 =
      latestValue !== null && latestYear !== null
        ? computeRequiredAnnualPace(latestValue, latestYear, t2029, 2029, higherIsBetter)
        : null;

    const status = classifyStatus(latestValue, targetAtLatest, higherIsBetter);

    let caveat: string;
    if (latestValue === null) {
      caveat =
        "Realisasi terbaru belum terverifikasi di snapshot publik repo; isi lewat data OPD/BPS sebelum digunakan di LKPJ/RKPD (PH-0019W).";
    } else if (m.rpjmd_id === "rpjmd.26") {
      caveat =
        "TPT 2025 (4,74%) berada di bawah target 2025 (6,57%), namun wajib memeriksa RSE kabupaten Sakernas dan pergeseran TPAK sebelum mengklaim penyebab (RISK-07).";
    } else if (latestYear !== null && latestYear < 2025) {
      const missingSpan = latestYear + 1 === 2025 ? "2025" : `${latestYear + 1}–2025`;
      caveat = `Data publik terakhir baru tersedia hingga ${latestYear} (dibandingkan terhadap target awal 2025); lengkapi angka ${missingSpan} lewat PH-0019W.`;
    } else {
      caveat =
        "Perbandingan bersifat deskriptif terhadap Tabel 3.3 RPJMD 2025–2029, bukan klaim sebab-akibat program tertentu.";
    }

    return {
      rpjmdId: m.rpjmd_id,
      misi: m.misi,
      indicatorName: m.indicator_name,
      unit: m.unit,
      higherIsBetter,
      priorityWave1: m.priority_wave1_dossier,
      rkpdSlot: m.rkpd_renja_slot,
      lppdSlot: m.lppd_lkpj_slot,
      primarySource: m.primary_data_source,
      latestYear,
      latestValue,
      targetAtLatestYear: targetAtLatest,
      target2027: t2027,
      target2029: t2029,
      target2030: t2030,
      gapVsLatestTarget: gap,
      requiredAnnualPaceTo2027: pace2027,
      requiredAnnualPaceTo2029: pace2029,
      status,
      caveat,
    };
  });

  const fiscalRows = new Map(
    (djpk.summary_series_2020_2026 ?? []).map((r) => [r.year, r])
  );
  const f2020 = fiscalRows.get(2020);
  const f2024 = fiscalRows.get(2024);
  const f2025 = fiscalRows.get(2025);
  const f2026 = fiscalRows.get(2026);

  const tkdd2025 = toMiliar(f2025?.tkdd_portal_total_anggaran_rp);
  const tkdd2026 = toMiliar(f2026?.tkdd_portal_total_anggaran_rp);
  const dd2025 = toMiliar(f2025?.dana_desa_anggaran_rp);
  const dd2026 = toMiliar(f2026?.dana_desa_anggaran_rp);

  const fiscalContext: FiscalCapacityContext = {
    sourceRef:
      "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.json",
    djpkHistoricalLabel:
      djpk.ref_area?.djpk_sikd_labels_by_year?.["2026"] ?? "Kab. Pontianak",
    belanjaModal2024Pct:
      f2024?.ratios_pct?.porsi_belanja_modal_dari_belanja_realisasi ?? null,
    belanjaModal2025Pct:
      f2025?.ratios_pct?.porsi_belanja_modal_dari_belanja_realisasi ?? null,
    belanjaModal2026PaguPct:
      f2026?.ratios_pct?.porsi_belanja_modal_dari_belanja_anggaran ?? null,
    belanjaPegawai2026PaguPct:
      f2026?.ratios_pct?.porsi_belanja_pegawai_dari_belanja_anggaran ?? null,
    tkdd2025PaguMiliar: tkdd2025,
    tkdd2026PaguMiliar: tkdd2026,
    tkddChangePct: pctChange(tkdd2025, tkdd2026),
    danaDesa2025PaguMiliar: dd2025,
    danaDesa2026PaguMiliar: dd2026,
    danaDesaChangePct: pctChange(dd2025, dd2026),
    pad2020RealisasiMiliar: toMiliar(f2020?.pad_realisasi_rp),
    pad2025RealisasiMiliar: toMiliar(f2025?.pad_realisasi_rp),
    antiCausalGuardrailNote:
      "Penyandingan lintasan RPJMD dengan tren APBD/TKDD DJPK bersifat murni deskriptif (konteks ruang fiskal P7). Tidak menyimpulkan bahwa perubahan anggaran secara tunggal menyebabkan naik/turunnya indikator makro (RISK-07).",
  };

  return {
    schemaVersion: "1.0.0",
    phaseId: "PH-0035B",
    referenceYear,
    counts: {
      totalIndicators: indicators.length,
      withVerifiedLatestData: indicators.filter((i) => i.latestValue !== null).length,
      tercapai: indicators.filter((i) => i.status === "tercapai").length,
      mendekati: indicators.filter((i) => i.status === "mendekati").length,
      perluPercepatan: indicators.filter((i) => i.status === "perlu-percepatan").length,
      belumAdaData: indicators.filter((i) => i.status === "belum-ada-data").length,
    },
    fiscalContext,
    indicators,
  };
}
