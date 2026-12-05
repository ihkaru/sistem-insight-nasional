/**
 * Vertical Slice: target-trajectory-tracker (PH-0035B)
 * Pelacak deterministik lintasan 26 Target RPJMD 2025-2029 vs realisasi publik terakhir
 * + penyandingan deskriptif kapasitas fiskal SIKD DJPK (P7) tanpa klaim sebab (RISK-07).
 */

export type TargetStatus =
  | "tercapai"
  | "mendekati"
  | "perlu-percepatan"
  | "belum-ada-data";

export interface TargetBound {
  raw: string;
  low: number;
  high: number;
  isRange: boolean;
}

export interface IndicatorTrajectory {
  rpjmdId: string;
  misi: number;
  indicatorName: string;
  unit: string;
  higherIsBetter: boolean;
  priorityWave1: boolean;
  rkpdSlot: string;
  lppdSlot: string;
  primarySource: string;
  latestYear: number | null;
  latestValue: number | null;
  targetAtLatestYear: TargetBound | null;
  target2027: TargetBound;
  target2029: TargetBound;
  target2030: TargetBound;
  /** Positive gap means already better than target; negative means shortfall against target. */
  gapVsLatestTarget: number | null;
  /** Annual change required from latestYear to 2027 (signed: + must increase, - must decrease). */
  requiredAnnualPaceTo2027: number | null;
  /** Annual change required from latestYear to 2029 (signed). */
  requiredAnnualPaceTo2029: number | null;
  status: TargetStatus;
  caveat: string;
}

export interface FiscalCapacityContext {
  sourceRef: string;
  djpkHistoricalLabel: string;
  belanjaModal2024Pct: number | null;
  belanjaModal2025Pct: number | null;
  belanjaModal2026PaguPct: number | null;
  belanjaPegawai2026PaguPct: number | null;
  tkdd2025PaguMiliar: number | null;
  tkdd2026PaguMiliar: number | null;
  tkddChangePct: number | null;
  danaDesa2025PaguMiliar: number | null;
  danaDesa2026PaguMiliar: number | null;
  danaDesaChangePct: number | null;
  pad2020RealisasiMiliar: number | null;
  pad2025RealisasiMiliar: number | null;
  antiCausalGuardrailNote: string;
}

export interface TrajectoryReport {
  schemaVersion: "1.0.0";
  phaseId: "PH-0035B";
  referenceYear: number;
  counts: {
    totalIndicators: number;
    withVerifiedLatestData: number;
    tercapai: number;
    mendekati: number;
    perluPercepatan: number;
    belumAdaData: number;
  };
  fiscalContext: FiscalCapacityContext;
  indicators: IndicatorTrajectory[];
}
