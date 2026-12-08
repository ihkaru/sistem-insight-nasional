import type {
  ApbdesMempawahSummary,
  ApbdesYearPoint,
  DistribusiPengeluaran2026Item,
  GiniB40Kalbar2026,
  JamKerja2024Summary,
  KalbarNakerUpahPoint,
  NutritionYearPoint,
  Podes2025Summary,
  SakernasTrendPoint,
  Susenas2026HunianSummary,
  UpahGenderKalbar2026,
} from "./welfare-micro-types";

export * from "./welfare-micro-types";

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

export interface QuarterlyEnclavePoint {
  period: string;
  pdrb_yoy_pct: number;
  pkrt_yoy_pct: number;
  pmtb_yoy_pct: number;
  pkrt_share_pct: number;
  pmtb_share_pct: number;
  divergence_pp: number;
}

export interface WalletYearPoint {
  year: string;
  real_exp_ribu: number;
  engel_share_pct: number | null;
  gini_ratio: number | null;
}

export interface PovertyYearPoint {
  year: string;
  p0_pct: number;
  p1_index: number;
  p2_index: number;
  tpt_pct: number | null;
  gk_ribu_rp: number;
}

export interface NamedMetricBar {
  label: string;
  value: number;
  display_value: string;
  highlight: boolean;
  group: string;
}

export interface KecamatanIdmPoint {
  kecamatan: string;
  desa_count: number;
  avg_idm: number;
  min_idm: number;
  max_idm: number;
}

export interface IndeksDesaKalbarRow {
  kab: string;
  total_desa: number;
  mandiri: number;
  maju: number;
  berkembang: number;
  tertinggal: number;
  sangat_tertinggal: number;
  mandiri_pct: number;
}

export interface PbjtCompareRow {
  label: string;
  value_2024_rp: number;
  value_2025_rp: number;
  yoy_pct: number;
}

export interface SimpleYearPoint {
  year: string;
  value: number;
}

export interface FinancingSummary {
  kur_2023_miliar_rp: number;
  kur_2023_debitur: number;
  kur_2024_debitur: number;
  kur_2025_debitur: number;
  umi_2024_debitur: number;
  umi_2025_debitur: number;
  kum_peduli_2025_debitur: number;
}

export interface GuardrailYearPoint {
  year: string;
  iklh_poin: number | null;
  beras_ribu_ton: number;
}

export interface Sp2kpMonthlyPricePoint {
  month: string;
  beras_medium_ribu: number;
  beras_premium_ribu: number;
  cabai_merah_keriting_ribu: number;
  cabai_rawit_merah_ribu: number;
}

export interface DtsenMetricHighlight {
  id: string;
  label: string;
  value: number;
  unit: string;
  share_pct: number | null;
  category: string;
}

export interface DtsenKecamatanRow {
  bps_code: string;
  kecamatan: string;
  keluarga: number;
  penduduk: number;
  belum_program: number;
  rtlh: number;
  tanpa_air_minum: number;
}

export interface DtsenPriorityVillageRow {
  bps_code: string;
  kecamatan: string;
  desa: string;
  prioritas: string;
  keluarga: number;
  penduduk: number;
  belum_program: number;
  rtlh: number;
}

export interface DtsenMempawahLive {
  versi_data: string;
  updated_date: string;
  period: string;
  total_keluarga_mempawah: number;
  total_penduduk_mempawah: number;
  total_lansia_mempawah: number;
  total_disabilitas_mempawah: number;
  total_keluarga_kalbar: number | null;
  total_keluarga_nasional: number | null;
  villages_covered: number;
  vulnerability_highlights: DtsenMetricHighlight[];
  kecamatan_rows: DtsenKecamatanRow[];
  priority_villages: DtsenPriorityVillageRow[];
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
  quarterly_2026: QuarterlyEnclavePoint[];
  quarterly_series: QuarterlyEnclavePoint[];
  wallet_series: WalletYearPoint[];
  nutrition_series: NutritionYearPoint[];
  poverty_series: PovertyYearPoint[];
  employment_breakdown: NamedMetricBar[];
  umk_benchmark: NamedMetricBar[];
  umk_history: SimpleYearPoint[];
  village_disparity: KecamatanIdmPoint[];
  indeks_desa_2025_kalbar: IndeksDesaKalbarRow[];
  pbjt_comparison: PbjtCompareRow[];
  umkm_sectors: NamedMetricBar[];
  laku_pandai_series: SimpleYearPoint[];
  financing_summary: FinancingSummary;
  guardrail_series: GuardrailYearPoint[];
  distribusi_2026: DistribusiPengeluaran2026Item[];
  sakernas_trend: SakernasTrendPoint[];
  jam_kerja_2024: JamKerja2024Summary | null;
  podes_2025: Podes2025Summary | null;
  hunian_2026: Susenas2026HunianSummary | null;
  gini_b40_kalbar_mar2026: GiniB40Kalbar2026 | null;
  kalbar_naker_upah_context: KalbarNakerUpahPoint[];
  upah_kalbar_gender_2026: UpahGenderKalbar2026 | null;
  apbdes_mempawah: ApbdesMempawahSummary | null;
  apbdes_history: ApbdesYearPoint[];
  sp2kp_monthly_series: Sp2kpMonthlyPricePoint[];
  dtsen_live?: DtsenMempawahLive;
  traps: WelfareMethodTrap[];
  roadmap_gaps: WelfareRoadmapGap[];
}
