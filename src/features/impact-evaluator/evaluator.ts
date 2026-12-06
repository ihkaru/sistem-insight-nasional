/**
 * Vertical Slice: impact-evaluator (PH-0056)
 * Objective Pre- vs Post-Pembinaan impact measurement engine tracking format defects,
 * OPD freshness, LK-01 SDS completeness, DSSD non-zero fill rate, RPJMD coverage,
 * live anomaly cohort reductions, and EPSS 38-indicator readiness.
 */

export interface ImpactMetricsSnapshot {
  snapshotDate: string;
  label: string;
  totalOpds: number;
  staleOpdsLe2023: number;
  lk01FilledOpds: number;
  xlsLegacyFileCount: number;
  dssdNonZeroPct: number;
  rpjmdVerifiedCount: number;
  rpjmdTotalCount: number;
  liveFlaggedRows: number;
  epssReadyIndicators: number;
  epssTotalIndicators: number;
}

export interface ImpactDeltaReport {
  schemaVersion: "1.0.0";
  phaseId: "PH-0056";
  baseline: ImpactMetricsSnapshot;
  current: ImpactMetricsSnapshot;
  deltas: {
    staleOpdsChange: number;
    lk01OpdsChange: number;
    xlsLegacyReductionPct: number;
    dssdFillPctPointDelta: number;
    rpjmdVerifiedDelta: number;
    anomalyRowsReductionPct: number;
    epssReadyDelta: number;
  };
  overallVerdict: "baseline_terkunci" | "membaik_terukur" | "stagnan_atau_mundur";
}

function round1(n: number): number {
  return Math.round(n * 10) / 10;
}

function reductionPct(before: number, after: number): number {
  if (before <= 0) return after === 0 ? 0 : -100;
  return round1(((before - after) / before) * 100);
}

export function comparePrePostImpact(
  baseline: ImpactMetricsSnapshot,
  current: ImpactMetricsSnapshot,
): ImpactDeltaReport {
  const staleOpdsChange = current.staleOpdsLe2023 - baseline.staleOpdsLe2023;
  const lk01OpdsChange = current.lk01FilledOpds - baseline.lk01FilledOpds;
  const xlsLegacyReductionPct = reductionPct(baseline.xlsLegacyFileCount, current.xlsLegacyFileCount);
  const dssdFillPctPointDelta = round1(current.dssdNonZeroPct - baseline.dssdNonZeroPct);
  const rpjmdVerifiedDelta = current.rpjmdVerifiedCount - baseline.rpjmdVerifiedCount;
  const anomalyRowsReductionPct = reductionPct(baseline.liveFlaggedRows, current.liveFlaggedRows);
  const epssReadyDelta = current.epssReadyIndicators - baseline.epssReadyIndicators;

  const isSameSnapshot =
    baseline.snapshotDate === current.snapshotDate &&
    staleOpdsChange === 0 &&
    lk01OpdsChange === 0 &&
    dssdFillPctPointDelta === 0 &&
    rpjmdVerifiedDelta === 0 &&
    anomalyRowsReductionPct === 0 &&
    epssReadyDelta === 0;

  const positiveSignals =
    (staleOpdsChange < 0 ? 1 : 0) +
    (lk01OpdsChange > 0 ? 1 : 0) +
    (xlsLegacyReductionPct > 0 ? 1 : 0) +
    (dssdFillPctPointDelta > 0 ? 1 : 0) +
    (rpjmdVerifiedDelta > 0 ? 1 : 0) +
    (anomalyRowsReductionPct > 0 ? 1 : 0) +
    (epssReadyDelta > 0 ? 1 : 0);

  const overallVerdict: ImpactDeltaReport["overallVerdict"] = isSameSnapshot
    ? "baseline_terkunci"
    : positiveSignals >= 2
      ? "membaik_terukur"
      : "stagnan_atau_mundur";

  return {
    schemaVersion: "1.0.0",
    phaseId: "PH-0056",
    baseline,
    current,
    deltas: {
      staleOpdsChange,
      lk01OpdsChange,
      xlsLegacyReductionPct,
      dssdFillPctPointDelta,
      rpjmdVerifiedDelta,
      anomalyRowsReductionPct,
      epssReadyDelta,
    },
    overallVerdict,
  };
}

export function renderImpactDeltaMarkdown(r: ImpactDeltaReport): string {
  const b = r.baseline;
  const c = r.current;
  const d = r.deltas;
  return [
    "# Pengukuran Dampak Objektif Pra vs Pasca Pembinaan Statistik Sektoral (`PH-0056`)",
    "",
    `> **Baseline:** \`${b.snapshotDate}\` (${b.label}) | **Pengukuran Terkini:** \`${c.snapshotDate}\` (${c.label}) | **Status:** \`${r.overallVerdict}\``,
    "",
    "| Dimensi Dampak | Baseline Pra-Pembinaan | Terkini | Perubahan Terukur |",
    "|---|---:|---:|---:|",
    `| OPD Tertinggal (<=2023) | ${b.staleOpdsLe2023} / ${b.totalOpds} | ${c.staleOpdsLe2023} / ${c.totalOpds} | ${d.staleOpdsChange} OPD |`,
    `| Kelengkapan LK-01 Kamus SDS | ${b.lk01FilledOpds} / ${b.totalOpds} | ${c.lk01FilledOpds} / ${c.totalOpds} | ${d.lk01OpdsChange >= 0 ? "+" : ""}${d.lk01OpdsChange} OPD |`,
    `| Berkas Format Lawas (.xls) | ${b.xlsLegacyFileCount} | ${c.xlsLegacyFileCount} | penurunan ${d.xlsLegacyReductionPct}% |`,
    `| Keterisian DSSD SIPD (Non-Nol) | ${b.dssdNonZeroPct}% | ${c.dssdNonZeroPct}% | ${d.dssdFillPctPointDelta >= 0 ? "+" : ""}${d.dssdFillPctPointDelta} pp |`,
    `| Realisasi 26 Target RPJMD | ${b.rpjmdVerifiedCount} / ${b.rpjmdTotalCount} | ${c.rpjmdVerifiedCount} / ${c.rpjmdTotalCount} | ${d.rpjmdVerifiedDelta >= 0 ? "+" : ""}${d.rpjmdVerifiedDelta} indikator |`,
    `| Baris Anomali Forensik Live | ${b.liveFlaggedRows.toLocaleString("id-ID")} | ${c.liveFlaggedRows.toLocaleString("id-ID")} | penurunan ${d.anomalyRowsReductionPct}% |`,
    `| Artefak 38 Indikator EPSS Siap | ${b.epssReadyIndicators} / ${b.epssTotalIndicators} | ${c.epssReadyIndicators} / ${c.epssTotalIndicators} | ${d.epssReadyDelta >= 0 ? "+" : ""}${d.epssReadyDelta} indikator |`,
    "",
  ].join("\n");
}
