/**
 * Vertical Slice: live-db-bridge (PH-0031D)
 * Deterministic bridge from live Central DB (`https://sin.dvlpid.my.id`) to downstream products
 * (`target-trajectory-tracker`, `indicator-dossier`, `insight-deck`, & `insight-synthesizer`).
 */

export interface RpjmdLiveMappingSpec {
  rpjmdId: string;
  indicatorId: string;
  areaCode: string;
  /** Optional scale multiplier to align live DB unit to RPJMD unit (e.g. Juta -> Triliun = 1e-6). */
  scaleMultiplier?: number;
  targetUnitLabel: string;
  sourceLabel: string;
  /** Optional companion indicator (e.g. PMA USD alongside PMDN IDR). */
  companionNote?: string;
}

export interface LiveRpjmdRealization {
  rpjmdId: string;
  indicatorId: string;
  indicatorName: string;
  latestYear: number;
  latestPeriod: string;
  latestValue: number;
  unit: string;
  sourceLabel: string;
  dataQualityFlags: string[];
  facets: Record<string, string>;
  note?: string;
}

export interface PdrbRegionalBenchmarkRow {
  refAreaCode: string;
  areaLabel: string;
  period: string;
  adhbMiliar: number | null;
  adhkMiliar: number | null;
  yoyGrowthPct: number | null;
  flags: string[];
}

export interface LiveBridgeSnapshot {
  schemaVersion: "1.0.0";
  phaseId: "PH-0031D";
  syncedFrom: string;
  doctorSummary: {
    overallStatus: string;
    passedChecks: number;
    totalChecks: number;
    totalObservations: number;
    totalIndicators: number;
  };
  anomalyOverview: {
    totalFlaggedRows: number;
    totalFlaggedIndicators: number;
    distinctFlagTypes: number;
  };
  rpjmdRealizations: LiveRpjmdRealization[];
  pdrbLatestQuarter: {
    period: string;
    rows: PdrbRegionalBenchmarkRow[];
  };
}
