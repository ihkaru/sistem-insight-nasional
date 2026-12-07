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
  tpt_pct: number;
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

export interface DistribusiPengeluaran2026Item {
  kelompok: string;
  makanan_rp: number;
  bukan_makanan_rp: number;
  total_rp: number;
  engel_pct: number;
  pangsa_konsumsi_pct: number;
  kalori_kkal: number;
  protein_gram: number;
  rse_total_pct: number;
  rse_protein_pct: number;
}

export interface SakernasTrendPoint {
  year: string;
  formal_pct: number;
  informal_pct: number;
  total_bekerja: number;
}

export interface JamKerja2024Summary {
  penuh_35plus_pct: number;
  kurang_35_pct: number;
  jam_15_34_pct: number;
  jam_1_14_pct: number;
  jam_sementara_0_pct: number;
  pekerja_penuh_orang: number;
  pekerja_kurang_35_orang: number;
}

export interface Podes2025Summary {
  total_desa_kelurahan: number;
  desa_count: number;
  kelurahan_count: number;
  jalan_aspal_beton_desa: number;
  jalan_diperkeras_sadaniang_desa: number;
  internet_4g_5g_desa: number;
  internet_3g_desa: number;
  internet_blankspot_sadaniang_desa: number;
  pasar_permanen: number;
  pasar_semi_permanen: number;
  pertokoan: number;
  tanpa_pasar_desa: number;
  bank_pemerintah: number;
  bank_swasta: number;
  bpr: number;
  tanpa_bank_desa: number;
  puskesmas: number;
  pustu: number;
  rumah_sakit: number;
  klinik_utama: number;
  klinik_pratama: number;
  sid_aktif_diperbarui_desa: number;
  sid_tidak_diperbarui_desa: number;
  sid_tidak_ada_desa: number;
}

export interface Susenas2026HunianSummary {
  rumah_milik_sendiri_pct: number;
  bab_sendiri_pct: number;
  kloset_leher_angsa_pct: number;
  air_minum_kemasan_isi_ulang_pct: number;
  air_minum_sumur_terlindung_pct: number;
  air_minum_lainnya_pct: number;
  air_mandi_tak_terlindung_pct: number;
  listrik_pln_pct: number;
  tangki_septik_pct: number;
  tinja_danau_laut_pct: number;
}

export interface GiniB40Kalbar2026 {
  gini_total: number;
  gini_perkotaan: number;
  gini_perdesaan: number;
  b40_pct: number;
  b40_perkotaan_pct: number;
  b40_perdesaan_pct: number;
  p0_maret_2026_pct: number;
}

export interface KalbarNakerUpahPoint {
  year: string;
  formal_pct: number;
  informal_pct: number;
  setengah_pengangguran_pct: number;
  upah_buruh_rp: number;
}

export interface UpahGenderKalbar2026 {
  laki_rp: number;
  perempuan_rp: number;
  total_rp: number;
  nasional_rp: number;
}

export interface ApbdesMempawahSummary {
  pendapatan_realisasi_2024_rp: number;
  pendapatan_anggaran_2025_rp: number;
  belanja_realisasi_2024_rp: number;
  belanja_anggaran_2025_rp: number;
  dana_desa_2025_rp: number;
  add_2025_rp: number;
  pades_2025_rp: number;
  penyelenggaraan_pemdes_2025_rp: number;
  pembangunan_desa_2025_rp: number;
  pemberdayaan_2025_rp: number;
  rse_pendapatan_2025_pct: number;
  rse_belanja_2025_pct: number;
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
  wallet_series: WalletYearPoint[];
  poverty_series: PovertyYearPoint[];
  employment_breakdown: NamedMetricBar[];
  umk_benchmark: NamedMetricBar[];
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
  traps: WelfareMethodTrap[];
  roadmap_gaps: WelfareRoadmapGap[];
}
