import { extractRows, type SinAnomalySummary, type SinQueryResponse, type SinRunner } from "../../shared/sin-client.ts";
import type {
  LiveBridgeSnapshot,
  LiveRpjmdRealization,
  PdrbRegionalBenchmarkRow,
  RpjmdLiveMappingSpec,
} from "./types.ts";

/**
 * Verified mapping of RPJMD Mempawah 2025-2029 targets to canonical live Postgres indicator IDs.
 * Covers 16/26 targets (10 BPS macro + 6 newly bridged OPD/DSSD/BPS investment indicators).
 */
export const RPJMD_LIVE_MAPPINGS: RpjmdLiveMappingSpec[] = [
  {
    rpjmdId: "rpjmd.01",
    indicatorId: "ckan.sekretariat-daerah.hasil-evaluasi-reformasi-birokrasi-pemkab-mempaw",
    areaCode: "6104",
    targetUnitLabel: "Indeks",
    sourceLabel: "Bank Oneda (Setda Mempawah) via sin live DB",
  },
  {
    rpjmdId: "rpjmd.02",
    indicatorId: "ckan.sekretariat-daerah.hasil-evaluasi-akuntabilitas-kinerja-pemkab-memp",
    areaCode: "6104",
    targetUnitLabel: "Nilai",
    sourceLabel: "Bank Oneda (Setda Mempawah) via sin live DB",
  },
  {
    rpjmdId: "rpjmd.06",
    indicatorId: "ckan.sekretariat-daerah.indeks-pelayanan-publik-ipp-organisasi-perangkat",
    areaCode: "6104",
    targetUnitLabel: "Indeks",
    sourceLabel: "Bank Oneda (Setda Mempawah) via sin live DB",
  },
  {
    rpjmdId: "rpjmd.07",
    indicatorId: "ckan.dinas-komunikasi-dan-informa.indeks-spbe",
    areaCode: "6104",
    targetUnitLabel: "Indeks",
    sourceLabel: "Bank Oneda (Diskominfo Mempawah) via sin live DB",
  },
  {
    rpjmdId: "rpjmd.08",
    indicatorId: "bps.ipm",
    areaCode: "6104",
    targetUnitLabel: "Indeks",
    sourceLabel: "BPS WebAPI (bps.ipm, seri LF SP2020) via sin live DB",
  },
  {
    rpjmdId: "rpjmd.09",
    indicatorId: "bps.uhh",
    areaCode: "6104",
    targetUnitLabel: "tahun",
    sourceLabel: "BPS WebAPI (bps.uhh) via sin live DB",
  },
  {
    rpjmdId: "rpjmd.11",
    indicatorId: "bps.rls",
    areaCode: "6104",
    targetUnitLabel: "Tahun",
    sourceLabel: "BPS WebAPI (bps.rls) via sin live DB",
  },
  {
    rpjmdId: "rpjmd.12",
    indicatorId: "bps.hls",
    areaCode: "6104",
    targetUnitLabel: "Tahun",
    sourceLabel: "BPS WebAPI (bps.hls) via sin live DB",
  },
  {
    rpjmdId: "rpjmd.19",
    indicatorId: "dssd.2.11.000004",
    areaCode: "6104",
    targetUnitLabel: "Indeks",
    sourceLabel: "DSSD SIPD e-Walidata (dssd.2.11.000004 IKLH) via sin live DB",
  },
  {
    rpjmdId: "rpjmd.21",
    indicatorId: "bps.lpe",
    areaCode: "6104",
    targetUnitLabel: "%",
    sourceLabel: "BPS WebAPI (bps.lpe) via sin live DB",
  },
  {
    rpjmdId: "rpjmd.22",
    indicatorId: "bps.gini",
    areaCode: "6104",
    targetUnitLabel: "Indeks",
    sourceLabel: "BPS WebAPI (bps.gini) via sin live DB",
  },
  {
    rpjmdId: "rpjmd.24",
    indicatorId: "bps.6100.v243",
    areaCode: "6104",
    scaleMultiplier: 1e-6,
    targetUnitLabel: "triliun rupiah (PMDN; belum termasuk PMA USD)",
    sourceLabel: "BPS Prov. Kalbar (bps.6100.v243 PMDN) via sin live DB",
    companionNote: "Hanya komponen PMDN (Juta -> Triliun); komponen PMA USD (bps.6100.v247) dilaporkan terpisah tanpa asumsi kurs.",
  },
  {
    rpjmdId: "rpjmd.25",
    indicatorId: "bps.miskin",
    areaCode: "6104",
    targetUnitLabel: "%",
    sourceLabel: "BPS WebAPI (bps.miskin) via sin live DB",
  },
  {
    rpjmdId: "rpjmd.26",
    indicatorId: "bps.tpt",
    areaCode: "6104",
    targetUnitLabel: "%",
    sourceLabel: "BPS WebAPI (bps.tpt) via sin live DB",
  },
];

const KALBAR_AREAS: Record<string, string> = {
  "6100": "Provinsi Kalimantan Barat",
  "6101": "Kab. Sambas",
  "6102": "Kab. Bengkayang",
  "6103": "Kab. Landak",
  "6104": "Kab. Mempawah",
  "6105": "Kab. Sanggau",
  "6106": "Kab. Ketapang",
  "6107": "Kab. Sintang",
  "6108": "Kab. Kapuas Hulu",
  "6109": "Kab. Sekadau",
  "6110": "Kab. Melawi",
  "6111": "Kab. Kayong Utara",
  "6112": "Kab. Kubu Raya",
  "6171": "Kota Pontianak",
  "6172": "Kota Singkawang",
};

function parseYear(period: string): number | null {
  const m = period.trim().match(/^((?:19|20)\d{2})/);
  return m ? Number(m[1]) : null;
}

export function pickLatestCleanAnnualRow(
  rows: ReturnType<typeof extractRows>,
): ReturnType<typeof extractRows>[number] | null {
  const candidates = rows
    .filter((r) => r.obs_value !== null && Number.isFinite(r.obs_value) && parseYear(r.time_period) !== null)
    .sort((a, b) => {
      const ya = parseYear(a.time_period) ?? 0;
      const yb = parseYear(b.time_period) ?? 0;
      if (yb !== ya) return yb - ya;
      // Prefer unflagged rows if same year
      const fa = a.attributes?.data_quality_flags?.length ?? 0;
      const fb = b.attributes?.data_quality_flags?.length ?? 0;
      if (fa !== fb) return fa - fb;
      return b.time_period.localeCompare(a.time_period);
    });
  return candidates[0] ?? null;
}

export function buildLiveBridgeSnapshot(
  runner: SinRunner,
  quarterPeriod = "2026 Triwulan I",
): LiveBridgeSnapshot {
  const doctorRaw = runner(["doctor", "--json"]) as {
    overall_status?: string;
    summary?: {
      passed_checks?: number;
      total_checks?: number;
      total_observations_current?: number;
      total_indicators?: number;
    };
  };
  const anomRaw = runner(["anomalies", "--limit", "1", "--json"]) as SinAnomalySummary;

  const rpjmdRealizations: LiveRpjmdRealization[] = [];
  for (const spec of RPJMD_LIVE_MAPPINGS) {
    const resp = runner([
      "query",
      "--indicator",
      spec.indicatorId,
      "--area",
      spec.areaCode,
      "--no-context",
      "--no-quality",
      "--limit",
      "30",
      "--json",
    ]) as SinQueryResponse;
    const best = pickLatestCleanAnnualRow(extractRows(resp));
    if (!best || best.obs_value === null) continue;
    const yr = parseYear(best.time_period);
    if (yr === null) continue;
    const mult = spec.scaleMultiplier ?? 1;
    const val = Math.round(best.obs_value * mult * 1000) / 1000;
    rpjmdRealizations.push({
      rpjmdId: spec.rpjmdId,
      indicatorId: spec.indicatorId,
      indicatorName: best.indicator_name,
      latestYear: yr,
      latestPeriod: best.time_period,
      latestValue: val,
      unit: spec.targetUnitLabel,
      sourceLabel: spec.sourceLabel,
      dataQualityFlags: best.attributes?.data_quality_flags ?? [],
      facets: best.attributes?.facets ?? {},
      ...(spec.companionNote ? { note: spec.companionNote } : {}),
    });
  }

  // Pull live PDRB regional benchmark using SDMX 3.0 canonical facets (ADHB, ADHK, YoY)
  const adhbResp = runner([
    "query",
    "--indicator",
    "bps.6100.v443",
    "--period",
    quarterPeriod,
    "--facet",
    "price_basis=ADHB",
    "--no-context",
    "--no-quality",
    "--limit",
    "50",
    "--json",
  ]) as SinQueryResponse;
  const adhkResp = runner([
    "query",
    "--indicator",
    "bps.6100.v443",
    "--period",
    quarterPeriod,
    "--facet",
    "price_basis=ADHK",
    "--no-context",
    "--no-quality",
    "--limit",
    "50",
    "--json",
  ]) as SinQueryResponse;
  const yoyResp = runner([
    "query",
    "--indicator",
    "bps.6100.v445",
    "--period",
    quarterPeriod,
    "--facet",
    "growth_basis=yoy",
    "--no-context",
    "--no-quality",
    "--limit",
    "50",
    "--json",
  ]) as SinQueryResponse;

  const byArea = new Map<string, PdrbRegionalBenchmarkRow>();
  const ensureArea = (code: string): PdrbRegionalBenchmarkRow => {
    let row = byArea.get(code);
    if (!row) {
      row = {
        refAreaCode: code,
        areaLabel: KALBAR_AREAS[code] ?? code,
        period: quarterPeriod,
        adhbMiliar: null,
        adhkMiliar: null,
        yoyGrowthPct: null,
        flags: [],
      };
      byArea.set(code, row);
    }
    return row;
  };
  for (const r of extractRows(adhbResp)) {
    const row = ensureArea(r.ref_area_code);
    if (r.obs_value !== null) row.adhbMiliar = r.obs_value;
    for (const f of r.attributes?.data_quality_flags ?? []) {
      if (!row.flags.includes(f)) row.flags.push(f);
    }
  }
  for (const r of extractRows(adhkResp)) {
    const row = ensureArea(r.ref_area_code);
    if (r.obs_value !== null) row.adhkMiliar = r.obs_value;
  }
  for (const r of extractRows(yoyResp)) {
    const row = ensureArea(r.ref_area_code);
    if (r.obs_value !== null) row.yoyGrowthPct = r.obs_value;
  }

  const pdrbRows = Array.from(byArea.values()).sort((a, b) => a.refAreaCode.localeCompare(b.refAreaCode));

  return {
    schemaVersion: "1.0.0",
    phaseId: "PH-0031D",
    syncedFrom: "sin-central-db-live",
    doctorSummary: {
      overallStatus: doctorRaw.overall_status ?? "unknown",
      passedChecks: doctorRaw.summary?.passed_checks ?? 0,
      totalChecks: doctorRaw.summary?.total_checks ?? 0,
      totalObservations: doctorRaw.summary?.total_observations_current ?? 0,
      totalIndicators: doctorRaw.summary?.total_indicators ?? 0,
    },
    anomalyOverview: {
      totalFlaggedRows: anomRaw.total_flagged_rows ?? 0,
      totalFlaggedIndicators: anomRaw.total_flagged_indicators ?? 0,
      distinctFlagTypes: anomRaw.by_flag?.length ?? 0,
    },
    rpjmdRealizations,
    pdrbLatestQuarter: {
      period: quarterPeriod,
      rows: pdrbRows,
    },
  };
}
