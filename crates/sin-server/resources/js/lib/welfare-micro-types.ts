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

export interface NutritionYearPoint {
  year: string;
  kalori_kkal: number | null;
  protein_gram: number | null;
}

export interface ApbdesYearPoint {
  year: string;
  status: string;
  pendapatan_rp: number;
  belanja_rp: number;
  dana_desa_rp: number;
  add_rp: number;
  pades_rp: number;
  pemdes_rp: number;
  pembangunan_rp: number;
  pemberdayaan_rp: number;
}

export interface SakernasTrendPoint {
  year: string;
  formal_pct: number;
  informal_pct: number;
  total_bekerja: number | null;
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
  setengah_pengangguran_pct: number | null;
  upah_buruh_rp: number | null;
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
