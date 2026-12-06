/**
 * Vertical Slice: spatial-micro-targeting (PH-0035C)
 * Connects Macro RPJMD & OPD priorities to Micro intervention targets across 9 Kecamatan & 67 Desa
 * using Wilkerstat 2026_1 (`90.915` buildings, `40.363` businesses) + deterministic Privacy-Safe
 * Enclave Aggregator Validator (`k >= 5` small-cell suppression + zero-PII/BNBA guard per EA-02).
 */

export interface WilkerstatVillage {
  geo_id: string;
  bps_code: string;
  kemendagri_code: string;
  name: string;
  status_administrasi: string;
  kecamatan_name: string;
  kecamatan_bps_code: string;
  desa_cantik_cohort: string | null;
  wilkerstat_2026_1: {
    sls_total: number;
    kk: number;
    btt: number;
    bttk: number;
    bku: number;
    usaha: number;
  };
  derived_ratios: {
    usaha_per_100_kk: number;
    kk_per_sls: number;
    bttk_pct_of_btt_plus_bttk: number;
  };
}

export interface WilkerstatKecamatan {
  geo_id: string;
  bps_code: string;
  kemendagri_code: string;
  name: string;
  desa_kelurahan_count: number;
  desa_cantik_count: number;
  wilkerstat_2026_1: {
    sls_total: number;
    kk: number;
    usaha: number;
  };
  derived_ratios: {
    usaha_per_100_kk: number;
    kk_per_sls: number;
    bttk_pct_of_btt_plus_bttk: number;
  };
}

export interface SpatialMicroTargetingReport {
  schemaVersion: "1.0.0";
  phaseId: "PH-0035C";
  privacyZone: "zona_2_agregat_non_pii";
  totals: {
    kecamatan: number;
    desaKelurahan: number;
    sls: number;
    kk: number;
    usaha: number;
  };
  topUmkmBusinessDesa: Array<{
    bpsCode: string;
    name: string;
    kecamatan: string;
    usaha: number;
    kk: number;
    usahaPer100Kk: number;
    recommendedOpd: string;
  }>;
  topDensityDesa: Array<{
    bpsCode: string;
    name: string;
    kecamatan: string;
    kkPerSls: number;
    slsTotal: number;
    kk: number;
  }>;
  kecamatanRanking: Array<{
    bpsCode: string;
    name: string;
    desaCount: number;
    kk: number;
    usaha: number;
    usahaPer100Kk: number;
    desaCantikCount: number;
  }>;
}

export interface EnclaveAggregateRow {
  geo_code: string;
  parent_geo_code?: string;
  category: string;
  count: number;
  [key: string]: unknown;
}

export interface EnclavePrivacyValidationResult {
  approved: boolean;
  piiColumnsDetected: string[];
  primarySuppressedCount: number;
  secondaryDisclosureWarnings: string[];
  sanitizedRows: Array<EnclaveAggregateRow & { suppressed: boolean; display_value: string }>;
}

const FORBIDDEN_PII_KEY_RE =
  /(^|_)(nik|no_?kk|nama(_?(lengkap|warga|pemilik|krt|usaha))?|alamat|telepon|no_?hp|email|npwp|nib_?individu|koordinat_?rumah|bnba|id_?art|id_?ruta)($|_)/i;

/**
 * Deterministic Privacy-Safe Enclave Aggregator Validator (`EA-02`, UU 16/1997, UU 27/2022 PDP).
 * - Blocks release immediately if ANY PII/BNBA key exists in incoming enclave rows.
 * - Suppresses any non-zero cell with `count < minCellK` (default `k = 5`).
 * - Warns on secondary disclosure risk when exactly 1 cell is suppressed within a parent group.
 */
export function validateEnclaveAggregatePayload(
  rows: EnclaveAggregateRow[],
  minCellK = 5,
): EnclavePrivacyValidationResult {
  const piiSet = new Set<string>();
  for (const row of rows) {
    for (const key of Object.keys(row)) {
      if (FORBIDDEN_PII_KEY_RE.test(key)) {
        piiSet.add(key);
      }
    }
  }
  const piiColumnsDetected = Array.from(piiSet).sort();
  if (piiColumnsDetected.length > 0) {
    return {
      approved: false,
      piiColumnsDetected,
      primarySuppressedCount: 0,
      secondaryDisclosureWarnings: [
        `BLOKIR EA-02: terdeteksi kolom PII/BNBA (${piiColumnsDetected.join(", ")}) — dilarang keluar dari Enklave Mikro internal BPS.`,
      ],
      sanitizedRows: [],
    };
  }

  const suppressedByParent = new Map<string, number>();
  let primarySuppressedCount = 0;
  const sanitizedRows = rows.map((row) => {
    const isSmallCell = row.count > 0 && row.count < minCellK;
    if (isSmallCell) {
      primarySuppressedCount++;
      const pKey = `${row.parent_geo_code ?? "root"}::${row.category}`;
      suppressedByParent.set(pKey, (suppressedByParent.get(pKey) ?? 0) + 1);
    }
    return {
      ...row,
      count: isSmallCell ? -1 : row.count,
      suppressed: isSmallCell,
      display_value: isSmallCell ? `<${minCellK} (disupresi EA-02)` : String(row.count),
    };
  });

  const secondaryDisclosureWarnings: string[] = [];
  for (const [groupKey, supCnt] of suppressedByParent.entries()) {
    if (supCnt === 1) {
      secondaryDisclosureWarnings.push(
        `Risiko pengungkapan sekunder (secondary disclosure) pada grup \`${groupKey}\`: hanya 1 sel disupresi sehingga nilainya dapat dihitung balik dari total; terapkan supresi komplementer pada sel terkecil kedua.`,
      );
    }
  }

  return {
    approved: true,
    piiColumnsDetected: [],
    primarySuppressedCount,
    secondaryDisclosureWarnings,
    sanitizedRows,
  };
}

export function buildSpatialMicroTargetingReport(data: {
  kecamatan: WilkerstatKecamatan[];
  villages: WilkerstatVillage[];
}): SpatialMicroTargetingReport {
  const topUmkmBusinessDesa = [...data.villages]
    .sort((a, b) => b.wilkerstat_2026_1.usaha - a.wilkerstat_2026_1.usaha)
    .slice(0, 12)
    .map((v) => ({
      bpsCode: v.bps_code,
      name: v.name,
      kecamatan: v.kecamatan_name,
      usaha: v.wilkerstat_2026_1.usaha,
      kk: v.wilkerstat_2026_1.kk,
      usahaPer100Kk: v.derived_ratios.usaha_per_100_kk,
      recommendedOpd: "DPMPTSPKUKM & Disperindagnaker (siap sambung agregat SE2026)",
    }));

  const topDensityDesa = [...data.villages]
    .sort((a, b) => b.derived_ratios.kk_per_sls - a.derived_ratios.kk_per_sls)
    .slice(0, 10)
    .map((v) => ({
      bpsCode: v.bps_code,
      name: v.name,
      kecamatan: v.kecamatan_name,
      kkPerSls: v.derived_ratios.kk_per_sls,
      slsTotal: v.wilkerstat_2026_1.sls_total,
      kk: v.wilkerstat_2026_1.kk,
    }));

  const kecamatanRanking = [...data.kecamatan]
    .sort((a, b) => b.wilkerstat_2026_1.usaha - a.wilkerstat_2026_1.usaha)
    .map((k) => ({
      bpsCode: k.bps_code,
      name: k.name,
      desaCount: k.desa_kelurahan_count,
      kk: k.wilkerstat_2026_1.kk,
      usaha: k.wilkerstat_2026_1.usaha,
      usahaPer100Kk: k.derived_ratios.usaha_per_100_kk,
      desaCantikCount: k.desa_cantik_count,
    }));

  return {
    schemaVersion: "1.0.0",
    phaseId: "PH-0035C",
    privacyZone: "zona_2_agregat_non_pii",
    totals: {
      kecamatan: data.kecamatan.length,
      desaKelurahan: data.villages.length,
      sls: data.villages.reduce((s, v) => s + v.wilkerstat_2026_1.sls_total, 0),
      kk: data.villages.reduce((s, v) => s + v.wilkerstat_2026_1.kk, 0),
      usaha: data.villages.reduce((s, v) => s + v.wilkerstat_2026_1.usaha, 0),
    },
    topUmkmBusinessDesa,
    topDensityDesa,
    kecamatanRanking,
  };
}

export function renderSpatialMicroTargetingMarkdown(report: SpatialMicroTargetingReport): string {
  const lines = [
    "# Peta Prioritas Intervensi Mikro 9 Kecamatan & 67 Desa/Kelurahan Mempawah (`PH-0035C`)",
    "",
    `> Basis spasial resmi: **Wilkerstat 2026_1** (**${report.totals.kecamatan}** kecamatan, **${report.totals.desaKelurahan}** desa/kelurahan, **${report.totals.sls.toLocaleString("id-ID")}** SLS, **${report.totals.kk.toLocaleString("id-ID")}** KK, **${report.totals.usaha.toLocaleString("id-ID")}** usaha). Zona privasi: \`${report.privacyZone}\` (bebas BNBA, siap sambung agregat enklave \`SE2026\` & \`DTSEN\` dengan supresi sel kecil \`k >= 5\`).`,
    "",
    "## 1. Sebaran Konsentrasi Usaha & KK per Kecamatan",
    "",
    "| Kode BPS | Kecamatan | Desa/Kel | KK | Jumlah Usaha | Usaha / 100 KK | Desa Cantik |",
    "|---|---|---:|---:|---:|---:|---:|",
  ];
  for (const k of report.kecamatanRanking) {
    lines.push(
      `| \`${k.bpsCode}\` | ${k.name} | ${k.desaCount} | ${k.kk.toLocaleString("id-ID")} | ${k.usaha.toLocaleString("id-ID")} | ${k.usahaPer100Kk} | ${k.desaCantikCount} |`,
    );
  }
  lines.push(
    "",
    "## 2. 12 Desa/Kelurahan Prioritas Klaster Usaha & Perizinan (Lokus DPMPTSP-UKM / `SE2026`)",
    "",
    "| No | Desa/Kelurahan | Kecamatan | Jumlah Usaha | KK | Rasio Usaha/100 KK | OPD Pengguna |",
    "|---:|---|---|---:|---:|---:|---|",
  );
  report.topUmkmBusinessDesa.forEach((d, idx) => {
    lines.push(
      `| ${idx + 1} | ${d.name} (\`${d.bpsCode}\`) | ${d.kecamatan} | ${d.usaha.toLocaleString("id-ID")} | ${d.kk.toLocaleString("id-ID")} | ${d.usahaPer100Kk} | ${d.recommendedOpd} |`,
    );
  });
  lines.push("");
  return lines.join("\n");
}
