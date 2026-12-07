export interface WelfareHeadlineVerdict {
  status: string;
  status_label: string;
  title: string;
  summary: string;
  decision_rule: string;
}

export interface WelfareMeterMetric {
  label: string;
  value: string;
  period: string;
  source_label: string;
  scope_badge: string;
  note: string;
}

export interface WelfareMeterCard {
  id: string;
  code: string;
  title: string;
  subtitle: string;
  status: "alert" | "partial" | "ok" | string;
  status_label: string;
  takeaway: string;
  metrics: WelfareMeterMetric[];
  missing_items: string[];
}

export interface EnclaveYearPoint {
  year: string;
  pdrb_lpe_pct: number;
  pkrt_lpe_pct: number;
  pmtb_lpe_pct: number;
  pkrt_share_pct: number;
  pmtb_share_pct: number;
  real_exp_ribu: number;
  poverty_p0_pct: number;
}

export interface KecamatanIdmPoint {
  kecamatan: string;
  desa_count: number;
  avg_idm: number;
  min_idm: number;
  max_idm: number;
}

export interface PbjtCompareRow {
  label: string;
  value_2024_rp: number;
  value_2025_rp: number;
  yoy_pct: number;
}

export interface WelfareMethodTrap {
  id: string;
  title: string;
  rule: string;
  example: string;
}

export interface WelfareRoadmapGap {
  id: string;
  meter_label: string;
  indicator_title: string;
  status_label: string;
  target_window: string;
  source_plan: string;
  action_url: string;
}

export interface WelfareDashboardReport {
  generated_date: string;
  ref_area_name: string;
  provenance_note: string;
  headline_verdict: WelfareHeadlineVerdict;
  available_count: number;
  gap_count: number;
  meters: WelfareMeterCard[];
  enclave_series: EnclaveYearPoint[];
  village_disparity: KecamatanIdmPoint[];
  pbjt_comparison: PbjtCompareRow[];
  traps: WelfareMethodTrap[];
  roadmap_gaps: WelfareRoadmapGap[];
}
