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

export interface DtsenConvergenceTier {
  id: string;
  label: string;
  keluarga: number;
  share_pct: number;
}

export interface DtsenKalbarRankRow {
  rank: number;
  bps_code: string;
  nama_kabkot: string;
  keluarga: number;
  penduduk: number;
  is_mempawah: boolean;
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
  belum_pangan?: number;
  belum_pkh?: number;
  usia_produktif_nganggur?: number;
  memiliki_usaha?: number;
  wilkerstat_kk?: number;
  sls_count?: number;
  desil1_rate_pct?: number | null;
}

export interface DtsenMempawahLive {
  versi_data: string;
  updated_date: string;
  period: string;
  total_keluarga_mempawah: number;
  total_penduduk_mempawah: number;
  total_lansia_mempawah: number;
  total_disabilitas_mempawah: number;
  penduduk_desa?: number;
  penduduk_kelurahan?: number;
  total_keluarga_kalbar: number | null;
  total_keluarga_nasional: number | null;
  mempawah_kalbar_rank?: number | null;
  villages_covered: number;
  convergence_ladder?: DtsenConvergenceTier[];
  livelihood_highlights?: DtsenMetricHighlight[];
  vulnerability_highlights: DtsenMetricHighlight[];
  kalbar_ranking?: DtsenKalbarRankRow[];
  kecamatan_rows: DtsenKecamatanRow[];
  priority_villages: DtsenPriorityVillageRow[];
  all_villages?: DtsenPriorityVillageRow[];
}

export interface WelfarePressureCard {
  id: string;
  category: string;
  label: string;
  value: string;
  period: string;
  tone: string;
  impact_on_warga: string;
  source: string;
}

export interface BmkgKecamatanForecastRow {
  adm4_code: string;
  kecamatan: string;
  desa_sampel: string;
  forecast_period: string;
  rain_max_mm: number;
  temp_max_c: number;
  wind_max_kmh: number;
  status_label: string;
}

export interface WelfareExternalPressureLive {
  total_rows_analyzed: number;
  cost_of_living_cards: WelfarePressureCard[];
  farmer_income_cards: WelfarePressureCard[];
  climate_warning_cards: WelfarePressureCard[];
  bmkg_kecamatan_forecasts: BmkgKecamatanForecastRow[];
}
