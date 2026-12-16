use crate::error::{SinError, SinResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub const WELFARE_SNAPSHOT_REL: &str =
    "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/welfare-dashboard-5plus1.json";

#[derive(Debug, Clone, Serialize)]
pub struct WelfareDashboardReport {
    pub generated_date: String,
    pub ref_area_name: String,
    pub provenance_note: String,
    pub headline_verdict: WelfareHeadlineVerdict,
    pub available_count: usize,
    pub gap_count: usize,
    pub meters: Vec<WelfareMeterCard>,
    pub enclave_series: Vec<EnclaveYearPoint>,
    pub quarterly_2026: Vec<QuarterlyEnclavePoint>,
    pub quarterly_series: Vec<QuarterlyEnclavePoint>,
    pub wallet_series: Vec<WalletYearPoint>,
    pub nutrition_series: Vec<NutritionYearPoint>,
    pub poverty_series: Vec<PovertyYearPoint>,
    pub employment_breakdown: Vec<NamedMetricBar>,
    pub umk_benchmark: Vec<NamedMetricBar>,
    pub umk_history: Vec<SimpleYearPoint>,
    pub village_disparity: Vec<KecamatanIdmPoint>,
    pub indeks_desa_2025_kalbar: Vec<IndeksDesaKalbarRow>,
    pub pbjt_comparison: Vec<PbjtCompareRow>,
    pub umkm_sectors: Vec<NamedMetricBar>,
    pub laku_pandai_series: Vec<SimpleYearPoint>,
    pub financing_summary: FinancingSummary,
    pub guardrail_series: Vec<GuardrailYearPoint>,
    pub distribusi_2026: Vec<DistribusiPengeluaran2026Item>,
    pub sakernas_trend: Vec<SakernasTrendPoint>,
    pub jam_kerja_2024: Option<JamKerja2024Summary>,
    pub podes_2025: Option<Podes2025Summary>,
    pub hunian_2026: Option<Susenas2026HunianSummary>,
    pub gini_b40_kalbar_mar2026: Option<GiniB40Kalbar2026>,
    pub kalbar_naker_upah_context: Vec<KalbarNakerUpahPoint>,
    pub upah_kalbar_gender_2026: Option<UpahGenderKalbar2026>,
    pub apbdes_mempawah: Option<ApbdesMempawahSummary>,
    pub apbdes_history: Vec<ApbdesYearPoint>,
    pub sp2kp_monthly_series: Vec<Sp2kpMonthlyPricePoint>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dtsen_live: Option<crate::DtsenMempawahLive>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_pressure_live: Option<crate::WelfareExternalPressureLive>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub macro_targets_2030: Option<crate::MacroTargetTrackerReport>,
    pub traps: Vec<WelfareMethodTrap>,
    pub roadmap_gaps: Vec<WelfareRoadmapGap>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistribusiPengeluaran2026Item {
    pub kelompok: String,
    pub makanan_rp: i64,
    pub bukan_makanan_rp: i64,
    pub total_rp: i64,
    pub engel_pct: f64,
    pub pangsa_konsumsi_pct: f64,
    pub kalori_kkal: f64,
    pub protein_gram: f64,
    pub rse_total_pct: f64,
    pub rse_protein_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SakernasTrendPoint {
    pub year: String,
    pub formal_pct: f64,
    pub informal_pct: f64,
    #[serde(default)]
    pub total_bekerja: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JamKerja2024Summary {
    pub penuh_35plus_pct: f64,
    pub kurang_35_pct: f64,
    pub jam_15_34_pct: f64,
    pub jam_1_14_pct: f64,
    pub jam_sementara_0_pct: f64,
    pub pekerja_penuh_orang: i64,
    pub pekerja_kurang_35_orang: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Podes2025Summary {
    pub total_desa_kelurahan: usize,
    pub desa_count: usize,
    pub kelurahan_count: usize,
    pub jalan_aspal_beton_desa: usize,
    pub jalan_diperkeras_sadaniang_desa: usize,
    pub internet_4g_5g_desa: usize,
    pub internet_3g_desa: usize,
    pub internet_blankspot_sadaniang_desa: usize,
    pub pasar_permanen: usize,
    pub pasar_semi_permanen: usize,
    pub pertokoan: usize,
    pub tanpa_pasar_desa: usize,
    pub bank_pemerintah: usize,
    pub bank_swasta: usize,
    pub bpr: usize,
    pub tanpa_bank_desa: usize,
    pub puskesmas: usize,
    pub pustu: usize,
    pub rumah_sakit: usize,
    pub klinik_utama: usize,
    pub klinik_pratama: usize,
    pub sid_aktif_diperbarui_desa: usize,
    pub sid_tidak_diperbarui_desa: usize,
    pub sid_tidak_ada_desa: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Susenas2026HunianSummary {
    pub rumah_milik_sendiri_pct: f64,
    pub bab_sendiri_pct: f64,
    pub kloset_leher_angsa_pct: f64,
    pub air_minum_kemasan_isi_ulang_pct: f64,
    pub air_minum_sumur_terlindung_pct: f64,
    pub air_minum_lainnya_pct: f64,
    pub air_mandi_tak_terlindung_pct: f64,
    pub listrik_pln_pct: f64,
    #[serde(default)]
    pub tangki_septik_pct: f64,
    #[serde(default)]
    pub tinja_danau_laut_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GiniB40Kalbar2026 {
    pub gini_total: f64,
    pub gini_perkotaan: f64,
    pub gini_perdesaan: f64,
    pub b40_pct: f64,
    pub b40_perkotaan_pct: f64,
    pub b40_perdesaan_pct: f64,
    pub p0_maret_2026_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KalbarNakerUpahPoint {
    pub year: String,
    pub formal_pct: f64,
    pub informal_pct: f64,
    #[serde(default)]
    pub setengah_pengangguran_pct: Option<f64>,
    #[serde(default)]
    pub upah_buruh_rp: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpahGenderKalbar2026 {
    pub laki_rp: i64,
    pub perempuan_rp: i64,
    pub total_rp: i64,
    pub nasional_rp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApbdesMempawahSummary {
    pub pendapatan_realisasi_2024_rp: f64,
    pub pendapatan_anggaran_2025_rp: f64,
    pub belanja_realisasi_2024_rp: f64,
    pub belanja_anggaran_2025_rp: f64,
    pub dana_desa_2025_rp: f64,
    pub add_2025_rp: f64,
    pub pades_2025_rp: f64,
    pub penyelenggaraan_pemdes_2025_rp: f64,
    pub pembangunan_desa_2025_rp: f64,
    pub pemberdayaan_2025_rp: f64,
    pub rse_pendapatan_2025_pct: f64,
    pub rse_belanja_2025_pct: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct WelfareHeadlineVerdict {
    pub status: String,
    pub status_label: String,
    pub title: String,
    pub summary: String,
    pub decision_rule: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WelfareMeterMetric {
    pub label: String,
    pub value: String,
    pub period: String,
    pub source_label: String,
    pub scope_badge: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WelfareMeterCard {
    pub id: String,
    pub code: String,
    pub title: String,
    pub subtitle: String,
    pub status: String,
    pub status_label: String,
    pub takeaway: String,
    pub metrics: Vec<WelfareMeterMetric>,
    pub missing_items: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EnclaveYearPoint {
    pub year: String,
    pub pdrb_lpe_pct: f64,
    pub pkrt_lpe_pct: f64,
    pub pmtb_lpe_pct: f64,
    pub pkrt_share_pct: f64,
    pub pmtb_share_pct: f64,
    pub real_exp_ribu: f64,
    pub poverty_p0_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuarterlyEnclavePoint {
    pub period: String,
    pub pdrb_yoy_pct: f64,
    pub pkrt_yoy_pct: f64,
    pub pmtb_yoy_pct: f64,
    pub pkrt_share_pct: f64,
    pub pmtb_share_pct: f64,
    pub divergence_pp: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct WalletYearPoint {
    pub year: String,
    pub real_exp_ribu: f64,
    pub engel_share_pct: Option<f64>,
    pub gini_ratio: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NutritionYearPoint {
    pub year: String,
    pub kalori_kkal: Option<f64>,
    pub protein_gram: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApbdesYearPoint {
    pub year: String,
    pub status: String,
    pub pendapatan_rp: f64,
    pub belanja_rp: f64,
    pub dana_desa_rp: f64,
    pub add_rp: f64,
    pub pades_rp: f64,
    pub pemdes_rp: f64,
    pub pembangunan_rp: f64,
    pub pemberdayaan_rp: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PovertyYearPoint {
    pub year: String,
    pub p0_pct: f64,
    pub p1_index: f64,
    pub p2_index: f64,
    pub tpt_pct: Option<f64>,
    pub gk_ribu_rp: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct NamedMetricBar {
    pub label: String,
    pub value: f64,
    pub display_value: String,
    pub highlight: bool,
    pub group: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct KecamatanIdmPoint {
    pub kecamatan: String,
    pub desa_count: usize,
    pub avg_idm: f64,
    pub min_idm: f64,
    pub max_idm: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndeksDesaKalbarRow {
    pub kab: String,
    pub total_desa: usize,
    pub mandiri: usize,
    pub maju: usize,
    pub berkembang: usize,
    pub tertinggal: usize,
    pub sangat_tertinggal: usize,
    pub mandiri_pct: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PbjtCompareRow {
    pub label: String,
    pub value_2024_rp: f64,
    pub value_2025_rp: f64,
    pub yoy_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimpleYearPoint {
    pub year: String,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct FinancingSummary {
    pub kur_2023_miliar_rp: f64,
    pub kur_2023_debitur: i64,
    pub kur_2024_debitur: i64,
    pub kur_2025_debitur: i64,
    pub umi_2024_debitur: i64,
    pub umi_2025_debitur: i64,
    pub kum_peduli_2025_debitur: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct GuardrailYearPoint {
    pub year: String,
    pub iklh_poin: Option<f64>,
    pub beras_ribu_ton: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sp2kpMonthlyPricePoint {
    pub month: String,
    pub beras_medium_ribu: f64,
    pub beras_premium_ribu: f64,
    pub cabai_merah_keriting_ribu: f64,
    pub cabai_rawit_merah_ribu: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct WelfareMethodTrap {
    pub id: String,
    pub title: String,
    pub rule: String,
    pub example: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WelfareRoadmapGap {
    pub id: String,
    pub meter_label: String,
    pub indicator_title: String,
    pub status_label: String,
    pub target_window: String,
    pub source_plan: String,
    pub action_url: String,
}

#[derive(Debug, Deserialize)]
struct WelfareSnapshotFile {
    generated_date: String,
    ref_area_name: String,
    provenance_note: String,
    meter_1_production_enclave: Meter1Raw,
    meter_2_household_wallet: Meter2Raw,
    meter_3_job_quality: Meter3Raw,
    meter_4_bottom_mobility: Meter4Raw,
    meter_5_spatial_umkm_fiscal: Meter5Raw,
    meter_6_guardrail: Meter6Raw,
}

#[derive(Debug, Deserialize)]
struct Meter1Raw {
    years: Vec<String>,
    pdrb_lpe_pct: BTreeMap<String, f64>,
    pkrt_lpe_pct: BTreeMap<String, f64>,
    pmtb_lpe_pct: BTreeMap<String, f64>,
    pkrt_share_pct: BTreeMap<String, f64>,
    pmtb_share_pct: BTreeMap<String, f64>,
    pdrb_per_kapita_adhb_juta_rp: BTreeMap<String, f64>,
    sectoral_2025_2026_highlights: Vec<SectoralRowRaw>,
    divergence_pp_2025: f64,
    pkrt_share_drop_2022_to_2025_pp: f64,
    #[serde(default)]
    quarterly_2026_expenditure: Vec<QuarterlyEnclavePoint>,
    #[serde(default)]
    quarterly_series_2023_2026: Vec<QuarterlyEnclavePoint>,
}

#[derive(Debug, Deserialize)]
struct SectoralRowRaw {
    sector_name: String,
    lpe_2026_q1_yoy_pct: f64,
    lpe_2026_q2_yoy_pct: f64,
    #[serde(default)]
    lpe_2026_q3_yoy_pct: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct Meter2Raw {
    pengeluaran_riil_ribu_rp_tahun: BTreeMap<String, f64>,
    engel_food_share_pct: BTreeMap<String, f64>,
    gini_ratio: BTreeMap<String, f64>,
    protein_gram_kapita_hari: BTreeMap<String, f64>,
    #[serde(default)]
    kalori_kkal_kapita_hari_2026: Option<f64>,
    #[serde(default)]
    kalori_kkal_series: BTreeMap<String, f64>,
    #[serde(default)]
    distribusi_pengeluaran_2026: Vec<DistribusiPengeluaran2026Item>,
    #[serde(default)]
    susenas_2026_hunian: Option<Susenas2026HunianSummary>,
    #[serde(default)]
    gini_b40_kalbar_mar2026: Option<GiniB40Kalbar2026>,
}

#[derive(Debug, Deserialize)]
struct Meter3Raw {
    tpt_pct: BTreeMap<String, f64>,
    tpak_pct: BTreeMap<String, f64>,
    sakernas_2023_employment_structure: Sakernas2023Raw,
    #[serde(default)]
    sakernas_2025_employment_structure: Option<Sakernas2023Raw>,
    #[serde(default)]
    sakernas_formal_informal_trend: Vec<SakernasTrendPoint>,
    #[serde(default)]
    sakernas_2024_jam_kerja: Option<JamKerja2024Summary>,
    #[serde(default)]
    kalbar_prov_2024_2026_context: Vec<KalbarNakerUpahPoint>,
    #[serde(default)]
    upah_kalbar_gender_2026: Option<UpahGenderKalbar2026>,
    #[serde(default)]
    umk_2025_kalbar_benchmark: Vec<UmkRowRaw>,
    #[serde(default)]
    umk_2026_kalbar_benchmark: Vec<UmkRowRaw>,
    #[serde(default)]
    umk_mempawah_history: Vec<SimpleYearPoint>,
    #[serde(default)]
    jamsos_pekerja_rentan_2025_prov: i64,
}

#[derive(Debug, Deserialize)]
struct UmkRowRaw {
    area: String,
    umk_rp: i64,
}

#[derive(Debug, Deserialize)]
struct Sakernas2023Raw {
    total_bekerja: i64,
    formal_pekerja: i64,
    formal_pct: f64,
    informal_pekerja: i64,
    informal_pct: f64,
    breakdown: SakernasBreakdownRaw,
}

#[derive(Debug, Deserialize)]
struct SakernasBreakdownRaw {
    buruh_karyawan_pegawai: i64,
    berusaha_dibantu_buruh_tetap: i64,
    berusaha_sendiri: i64,
    berusaha_dibantu_buruh_tak_tetap: i64,
    pekerja_keluarga_tak_dibayar: i64,
    pekerja_bebas_non_pertanian: i64,
    pekerja_bebas_pertanian: i64,
}

#[derive(Debug, Deserialize)]
struct Meter4Raw {
    p0_miskin_pct: BTreeMap<String, f64>,
    miskin_jumlah_ribu_jiwa: BTreeMap<String, f64>,
    garis_kemiskinan_rp_bln: BTreeMap<String, f64>,
    p1_kedalaman: BTreeMap<String, f64>,
    p2_keparahan: BTreeMap<String, f64>,
}

#[derive(Debug, Deserialize)]
struct Meter5Raw {
    idm_2023_summary: IdmSummaryRaw,
    usaha_mikro_quality_note: String,
    pbjt_bapenda_rp: PbjtMapRaw,
    wilkerstat_coverage: WilkerstatCoverageRaw,
    #[serde(default)]
    indeks_desa_2025_mempawah: Option<IndeksDesaKalbarRow>,
    #[serde(default)]
    indeks_desa_2025_kalbar_rank: Vec<IndeksDesaKalbarRow>,
    #[serde(default)]
    pembiayaan_kur_umi_mempawah: Option<PembiayaanRaw>,
    #[serde(default)]
    umkm_sidt_kbli_2020_mempawah: Option<UmkmSidtRaw>,
    #[serde(default)]
    podes_2025_mempawah: Option<Podes2025Summary>,
    #[serde(default)]
    apbdes_mempawah_2024_2025: Option<ApbdesMempawahSummary>,
    #[serde(default)]
    apbdes_history_2022_2025: Vec<ApbdesYearPoint>,
}

#[derive(Debug, Deserialize)]
struct PembiayaanRaw {
    kur_2023_nominal_rp: f64,
    kur_2023_debitur: i64,
    debitur_by_year: Vec<DebiturYearRaw>,
    agen_laku_pandai_by_year: BTreeMap<String, i64>,
}

#[derive(Debug, Deserialize)]
struct DebiturYearRaw {
    year: String,
    debitur_kur: i64,
    debitur_umi: i64,
    debitur_kum_peduli: i64,
}

#[derive(Debug, Deserialize)]
struct UmkmSidtRaw {
    total_units: i64,
    top_sectors: Vec<UmkmSectorRaw>,
}

#[derive(Debug, Deserialize)]
struct UmkmSectorRaw {
    sector: String,
    units: i64,
}

#[derive(Debug, Deserialize)]
struct IdmSummaryRaw {
    highest_avg: f64,
    lowest_avg: f64,
    kecamatan_gap: f64,
    by_kecamatan: Vec<IdmKecRaw>,
}

#[derive(Debug, Deserialize)]
struct IdmKecRaw {
    kecamatan: String,
    desa_count: usize,
    avg_idm: f64,
    min_idm: f64,
    max_idm: f64,
}

#[derive(Debug, Deserialize)]
struct PbjtMapRaw {
    makan_minum: BTreeMap<String, f64>,
    perhotelan: BTreeMap<String, f64>,
    tenaga_listrik: BTreeMap<String, f64>,
    hiburan: BTreeMap<String, f64>,
    parkir: BTreeMap<String, f64>,
}

#[derive(Debug, Deserialize)]
struct WilkerstatCoverageRaw {
    kecamatan_count: usize,
    desa_kelurahan_count: usize,
    kk_total: i64,
    usaha_total: i64,
}

#[derive(Debug, Deserialize)]
struct Meter6Raw {
    iklh_poin: BTreeMap<String, f64>,
    inflasi_yoy_terakhir: InflasiLastRaw,
    produksi_beras_ton: BTreeMap<String, f64>,
    ntp_kalbar_prov_context: Vec<NtpPointRaw>,
    #[serde(default)]
    sp2kp_sebukit_rama_latest: Option<Sp2kpLatestRaw>,
    #[serde(default)]
    sp2kp_sebukit_rama_monthly_2024_2026: Vec<Sp2kpMonthlyPricePoint>,
}

#[derive(Debug, Deserialize)]
struct Sp2kpLatestRaw {
    date: String,
    total_commodities: usize,
    beras_medium_rp: i64,
    beras_premium_rp: i64,
    beras_sphp_rp: i64,
    cabai_merah_keriting_rp: i64,
    cabai_rawit_merah_rp: i64,
    gula_curah_rp: i64,
    telur_ayam_ras_rp: i64,
    minyakita_rp: i64,
}

#[derive(Debug, Deserialize)]
struct InflasiLastRaw {
    period: String,
    kalbar_yoy_pct: f64,
    kota_pontianak_yoy_pct: f64,
}

#[derive(Debug, Deserialize)]
struct NtpPointRaw {
    value: f64,
}

fn fmt_dec(val: f64, digits: usize) -> String {
    format!("{val:.digits$}").replace('.', ",")
}

fn fmt_int_id(val: i64) -> String {
    let neg = val < 0;
    let digits: Vec<char> = val.abs().to_string().chars().collect();
    let mut out = String::new();
    for (idx, ch) in digits.iter().enumerate() {
        if idx > 0 && (digits.len() - idx) % 3 == 0 {
            out.push('.');
        }
        out.push(*ch);
    }
    if neg {
        format!("-{out}")
    } else {
        out
    }
}

fn short_sector_label(raw: &str) -> String {
    if raw.contains("Perdagangan") {
        "Perdagangan & Reparasi".into()
    } else if raw.contains("Akomodasi") {
        "Akomodasi & Makan-Minum".into()
    } else if raw.contains("Penyewaan") {
        "Jasa Penunjang & Sewa".into()
    } else if raw.contains("Pengangkutan") {
        "Transportasi & Gudang".into()
    } else if raw.contains("Informasi") {
        "Informasi & Komunikasi".into()
    } else if raw.contains("Listrik") {
        "Listrik, Gas, & Energi".into()
    } else if raw.contains("Kesehatan") {
        "Kesehatan & Sosial".into()
    } else {
        raw.to_string()
    }
}

fn pbjt_row(label: &str, m: &BTreeMap<String, f64>) -> PbjtCompareRow {
    let v24 = *m.get("2024").unwrap_or(&0.0);
    let v25 = *m.get("2025").unwrap_or(&0.0);
    let yoy = if v24 > 0.0 {
        ((v25 - v24) / v24) * 100.0
    } else {
        0.0
    };
    PbjtCompareRow {
        label: label.to_string(),
        value_2024_rp: v24,
        value_2025_rp: v25,
        yoy_pct: (yoy * 100.0).round() / 100.0,
    }
}

fn latest_kv(map: &BTreeMap<String, f64>) -> (String, f64) {
    map.iter()
        .next_back()
        .map(|(k, v)| (k.clone(), *v))
        .unwrap_or_else(|| ("-".to_string(), 0.0))
}

pub fn load_welfare_dashboard_report(repo_root: &Path) -> SinResult<WelfareDashboardReport> {
    let path = repo_root.join(WELFARE_SNAPSHOT_REL);
    let raw = fs::read_to_string(&path).map_err(|e| {
        SinError::NotFound(format!(
            "Snapshot kesejahteraan Dashboard 5+1 belum ditemukan ({}): {e}",
            path.display()
        ))
    })?;
    let snap: WelfareSnapshotFile = serde_json::from_str(&raw).map_err(|e| {
        SinError::Validation(format!("Format JSON snapshot kesejahteraan tidak valid: {e}"))
    })?;

    let m1 = &snap.meter_1_production_enclave;
    let m2 = &snap.meter_2_household_wallet;
    let m3 = &snap.meter_3_job_quality;
    let m4 = &snap.meter_4_bottom_mobility;
    let m5 = &snap.meter_5_spatial_umkm_fiscal;
    let m6 = &snap.meter_6_guardrail;

    let pdrb_25 = *m1.pdrb_lpe_pct.get("2025").unwrap_or(&0.0);
    let pkrt_25 = *m1.pkrt_lpe_pct.get("2025").unwrap_or(&0.0);
    let pkrt_sh_22 = *m1.pkrt_share_pct.get("2022").unwrap_or(&0.0);
    let pkrt_sh_25 = *m1.pkrt_share_pct.get("2025").unwrap_or(&0.0);
    let pmtb_24 = *m1.pmtb_lpe_pct.get("2024").unwrap_or(&0.0);
    let pdrb_kap_25 = *m1.pdrb_per_kapita_adhb_juta_rp.get("2025").unwrap_or(&0.0);
    let q3_26 = m1.quarterly_2026_expenditure.last();

    let ind_row = m1
        .sectoral_2025_2026_highlights
        .iter()
        .find(|s| s.sector_name.contains("Industri"));
    let agri_row = m1
        .sectoral_2025_2026_highlights
        .iter()
        .find(|s| s.sector_name.contains("Pertanian"));

    let (exp_y, exp_v) = latest_kv(&m2.pengeluaran_riil_ribu_rp_tahun);
    let (engel_y, engel_v) = latest_kv(&m2.engel_food_share_pct);
    let (gini_y, gini_v) = latest_kv(&m2.gini_ratio);
    let (prot_y, prot_v) = latest_kv(&m2.protein_gram_kapita_hari);

    let (tpt_y, tpt_v) = latest_kv(&m3.tpt_pct);
    let (_tpak_y, tpak_v) = latest_kv(&m3.tpak_pct);
    let sak = m3
        .sakernas_2025_employment_structure
        .as_ref()
        .unwrap_or(&m3.sakernas_2023_employment_structure);
    let sak_year = if m3.sakernas_2025_employment_structure.is_some() {
        "2025"
    } else {
        "2023"
    };
    let active_umk_rows = if !m3.umk_2026_kalbar_benchmark.is_empty() {
        &m3.umk_2026_kalbar_benchmark
    } else {
        &m3.umk_2025_kalbar_benchmark
    };
    let umk_mempawah = active_umk_rows
        .iter()
        .find(|x| x.area.to_lowercase().contains("mempawah"))
        .map(|x| x.umk_rp)
        .unwrap_or(3_220_801);

    let (p0_y, p0_v) = latest_kv(&m4.p0_miskin_pct);
    let (_, miskin_jiwa) = latest_kv(&m4.miskin_jumlah_ribu_jiwa);
    let (_, gk_v) = latest_kv(&m4.garis_kemiskinan_rp_bln);
    let (_, p1_v) = latest_kv(&m4.p1_kedalaman);
    let (_, p2_v) = latest_kv(&m4.p2_keparahan);

    let pbjt_rows = vec![
        pbjt_row("PBJT Makan & Minum", &m5.pbjt_bapenda_rp.makan_minum),
        pbjt_row("PBJT Jasa Perhotelan", &m5.pbjt_bapenda_rp.perhotelan),
        pbjt_row("PBJT Tenaga Listrik", &m5.pbjt_bapenda_rp.tenaga_listrik),
        pbjt_row("PBJT Kesenian & Hiburan", &m5.pbjt_bapenda_rp.hiburan),
        pbjt_row("PBJT Jasa Parkir", &m5.pbjt_bapenda_rp.parkir),
    ];
    let pbjt_mamin = &pbjt_rows[0];

    let (iklh_y, iklh_v) = latest_kv(&m6.iklh_poin);
    let iklh_prev = *m6.iklh_poin.get("2024").unwrap_or(&iklh_v);
    let (beras_y, beras_v) = latest_kv(&m6.produksi_beras_ton);
    let beras_24 = *m6.produksi_beras_ton.get("2024").unwrap_or(&beras_v);
    let beras_drop_pct = if beras_24 > 0.0 {
        ((beras_v - beras_24) / beras_24) * 100.0
    } else {
        0.0
    };
    let latest_ntp = m6.ntp_kalbar_prov_context.last();

    let enclave_series: Vec<EnclaveYearPoint> = m1
        .years
        .iter()
        .map(|yr| EnclaveYearPoint {
            year: yr.clone(),
            pdrb_lpe_pct: *m1.pdrb_lpe_pct.get(yr).unwrap_or(&0.0),
            pkrt_lpe_pct: *m1.pkrt_lpe_pct.get(yr).unwrap_or(&0.0),
            pmtb_lpe_pct: *m1.pmtb_lpe_pct.get(yr).unwrap_or(&0.0),
            pkrt_share_pct: *m1.pkrt_share_pct.get(yr).unwrap_or(&0.0),
            pmtb_share_pct: *m1.pmtb_share_pct.get(yr).unwrap_or(&0.0),
            real_exp_ribu: *m2.pengeluaran_riil_ribu_rp_tahun.get(yr).unwrap_or(&0.0),
            poverty_p0_pct: *m4.p0_miskin_pct.get(yr).unwrap_or(&0.0),
        })
        .collect();

    let wallet_series: Vec<WalletYearPoint> = m2
        .pengeluaran_riil_ribu_rp_tahun
        .iter()
        .map(|(yr, val)| WalletYearPoint {
            year: yr.clone(),
            real_exp_ribu: *val,
            engel_share_pct: m2.engel_food_share_pct.get(yr).copied(),
            gini_ratio: m2.gini_ratio.get(yr).copied(),
        })
        .collect();

    let mut nutrition_years = std::collections::BTreeSet::new();
    for yr in m2.kalori_kkal_series.keys() {
        nutrition_years.insert(yr.clone());
    }
    for yr in m2.protein_gram_kapita_hari.keys() {
        nutrition_years.insert(yr.clone());
    }
    let nutrition_series: Vec<NutritionYearPoint> = nutrition_years
        .into_iter()
        .map(|yr| NutritionYearPoint {
            kalori_kkal: m2.kalori_kkal_series.get(&yr).copied(),
            protein_gram: m2.protein_gram_kapita_hari.get(&yr).copied(),
            year: yr,
        })
        .collect();

    let poverty_series: Vec<PovertyYearPoint> = m4
        .p0_miskin_pct
        .iter()
        .map(|(yr, p0)| PovertyYearPoint {
            year: yr.clone(),
            p0_pct: *p0,
            p1_index: *m4.p1_kedalaman.get(yr).unwrap_or(&0.0),
            p2_index: *m4.p2_keparahan.get(yr).unwrap_or(&0.0),
            tpt_pct: m3.tpt_pct.get(yr).copied(),
            gk_ribu_rp: (*m4.garis_kemiskinan_rp_bln.get(yr).unwrap_or(&0.0) / 1000.0).round(),
        })
        .collect();

    let b = &sak.breakdown;
    let employment_breakdown = vec![
        NamedMetricBar {
            label: "Buruh / Karyawan / Pegawai".into(),
            value: b.buruh_karyawan_pegawai as f64,
            display_value: format!("{} org", fmt_int_id(b.buruh_karyawan_pegawai)),
            highlight: true,
            group: "Formal".into(),
        },
        NamedMetricBar {
            label: "Berusaha Sendiri".into(),
            value: b.berusaha_sendiri as f64,
            display_value: format!("{} org", fmt_int_id(b.berusaha_sendiri)),
            highlight: false,
            group: "Informal".into(),
        },
        NamedMetricBar {
            label: "Dibantu Buruh Tidak Tetap".into(),
            value: b.berusaha_dibantu_buruh_tak_tetap as f64,
            display_value: format!("{} org", fmt_int_id(b.berusaha_dibantu_buruh_tak_tetap)),
            highlight: false,
            group: "Informal".into(),
        },
        NamedMetricBar {
            label: "Pekerja Keluarga / Tak Dibayar".into(),
            value: b.pekerja_keluarga_tak_dibayar as f64,
            display_value: format!("{} org", fmt_int_id(b.pekerja_keluarga_tak_dibayar)),
            highlight: false,
            group: "Informal".into(),
        },
        NamedMetricBar {
            label: "Pekerja Bebas Non-Pertanian".into(),
            value: b.pekerja_bebas_non_pertanian as f64,
            display_value: format!("{} org", fmt_int_id(b.pekerja_bebas_non_pertanian)),
            highlight: false,
            group: "Informal".into(),
        },
        NamedMetricBar {
            label: "Pekerja Bebas Pertanian".into(),
            value: b.pekerja_bebas_pertanian as f64,
            display_value: format!("{} org", fmt_int_id(b.pekerja_bebas_pertanian)),
            highlight: false,
            group: "Informal".into(),
        },
        NamedMetricBar {
            label: "Berusaha Dibantu Buruh Tetap".into(),
            value: b.berusaha_dibantu_buruh_tetap as f64,
            display_value: format!("{} org", fmt_int_id(b.berusaha_dibantu_buruh_tetap)),
            highlight: true,
            group: "Formal".into(),
        },
    ];

    let umk_benchmark: Vec<NamedMetricBar> = active_umk_rows
        .iter()
        .map(|u| {
            let is_memp = u.area.to_lowercase().contains("mempawah");
            NamedMetricBar {
                label: u
                    .area
                    .replace("Kabupaten ", "Kab. ")
                    .replace("Provinsi Kalimantan Barat", "UMP Kalbar"),
                value: u.umk_rp as f64,
                display_value: format!("Rp{} jt", fmt_dec(u.umk_rp as f64 / 1_000_000.0, 2)),
                highlight: is_memp,
                group: if is_memp { "Wilayah Pantauan".into() } else { "Kalbar".into() },
            }
        })
        .collect();

    let village_disparity: Vec<KecamatanIdmPoint> = m5
        .idm_2023_summary
        .by_kecamatan
        .iter()
        .map(|k| KecamatanIdmPoint {
            kecamatan: k.kecamatan.clone(),
            desa_count: k.desa_count,
            avg_idm: k.avg_idm,
            min_idm: k.min_idm,
            max_idm: k.max_idm,
        })
        .collect();

    let pem = m5.pembiayaan_kur_umi_mempawah.as_ref();
    let deb24 = pem.and_then(|p| p.debitur_by_year.iter().find(|d| d.year == "2024"));
    let deb25 = pem.and_then(|p| p.debitur_by_year.iter().find(|d| d.year == "2025"));
    let financing_summary = FinancingSummary {
        kur_2023_miliar_rp: pem.map(|p| (p.kur_2023_nominal_rp / 1_000_000_000.0 * 100.0).round() / 100.0).unwrap_or(0.0),
        kur_2023_debitur: pem.map(|p| p.kur_2023_debitur).unwrap_or(0),
        kur_2024_debitur: deb24.map(|d| d.debitur_kur).unwrap_or(0),
        kur_2025_debitur: deb25.map(|d| d.debitur_kur).unwrap_or(0),
        umi_2024_debitur: deb24.map(|d| d.debitur_umi).unwrap_or(0),
        umi_2025_debitur: deb25.map(|d| d.debitur_umi).unwrap_or(0),
        kum_peduli_2025_debitur: deb25.map(|d| d.debitur_kum_peduli).unwrap_or(0),
    };

    let laku_pandai_series: Vec<SimpleYearPoint> = pem
        .map(|p| {
            p.agen_laku_pandai_by_year
                .iter()
                .map(|(y, v)| SimpleYearPoint {
                    year: y.clone(),
                    value: *v as f64,
                })
                .collect()
        })
        .unwrap_or_default();

    let umkm_sectors: Vec<NamedMetricBar> = m5
        .umkm_sidt_kbli_2020_mempawah
        .as_ref()
        .map(|u| {
            u.top_sectors
                .iter()
                .take(7)
                .map(|s| NamedMetricBar {
                    label: short_sector_label(&s.sector),
                    value: s.units as f64,
                    display_value: format!("{} unit", fmt_int_id(s.units)),
                    highlight: s.sector.contains("Perdagangan") || s.sector.contains("Akomodasi"),
                    group: "UMKM SIDT".into(),
                })
                .collect()
        })
        .unwrap_or_default();

    let guardrail_series: Vec<GuardrailYearPoint> = m6
        .produksi_beras_ton
        .iter()
        .map(|(yr, ton)| GuardrailYearPoint {
            year: yr.clone(),
            iklh_poin: m6.iklh_poin.get(yr).copied(),
            beras_ribu_ton: ((*ton / 1000.0) * 100.0).round() / 100.0,
        })
        .collect();

    let id25_memp = m5.indeks_desa_2025_mempawah.as_ref();
    let umkm_total = m5
        .umkm_sidt_kbli_2020_mempawah
        .as_ref()
        .map(|u| u.total_units)
        .unwrap_or(0);

    let b40_row = m2
        .distribusi_pengeluaran_2026
        .iter()
        .find(|d| d.kelompok.contains("Terbawah"));
    let t20_row = m2
        .distribusi_pengeluaran_2026
        .iter()
        .find(|d| d.kelompok.contains("Teratas"));
    let kalori_26 = m2.kalori_kkal_kapita_hari_2026.unwrap_or(1912.38);

    let meters = vec![
        WelfareMeterCard {
            id: "meter-1".into(),
            code: "Meteran 1".into(),
            title: "Produksi Daerah vs Belanja Warga".into(),
            subtitle: "Memisahkan lonjakan output korporasi/konstruksi dari belanja rumah tangga lokal.".into(),
            status: "alert".into(),
            status_label: "Kesenjangan Berlanjut s.d. 2026 Q3".into(),
            takeaway: format!(
                "Pada 2025, PDRB tumbuh +{}% vs PK-RT +{}% (selisih +{} pp). Data baru 2026 Q3 menunjukkan pola sama: PDRB +{}% vs PK-RT +{}% dengan porsi PK-RT turun lagi ke {}%.",
                fmt_dec(pdrb_25, 2),
                fmt_dec(pkrt_25, 2),
                fmt_dec(m1.divergence_pp_2025, 2),
                fmt_dec(q3_26.map(|q| q.pdrb_yoy_pct).unwrap_or(0.0), 2),
                fmt_dec(q3_26.map(|q| q.pkrt_yoy_pct).unwrap_or(0.0), 2),
                fmt_dec(q3_26.map(|q| q.pkrt_share_pct).unwrap_or(pkrt_sh_25), 2),
            ),
            metrics: vec![
                WelfareMeterMetric {
                    label: "PDRB vs PK-RT (Tahunan 2025)".into(),
                    value: format!("+{}% vs +{}%", fmt_dec(pdrb_25, 2), fmt_dec(pkrt_25, 2)),
                    period: "2025".into(),
                    source_label: "BPS Kab. Mempawah (PDRB Pengeluaran)".into(),
                    scope_badge: "Kab. Mempawah".into(),
                    note: format!("Porsi PK-RT menyusut {} pp sejak 2022 ({}% -> {}%) pasca lonjakan PMTB +{}%.", fmt_dec(m1.pkrt_share_drop_2022_to_2025_pp, 2), fmt_dec(pkrt_sh_22, 2), fmt_dec(pkrt_sh_25, 2), fmt_dec(pmtb_24, 2)),
                },
                WelfareMeterMetric {
                    label: "PDRB vs PK-RT Triwulanan Terkini".into(),
                    value: format!(
                        "+{}% vs +{}% (Share {}%)",
                        fmt_dec(q3_26.map(|q| q.pdrb_yoy_pct).unwrap_or(0.0), 2),
                        fmt_dec(q3_26.map(|q| q.pkrt_yoy_pct).unwrap_or(0.0), 2),
                        fmt_dec(q3_26.map(|q| q.pkrt_share_pct).unwrap_or(0.0), 2),
                    ),
                    period: "2026 Q3".into(),
                    source_label: "BPS Kab. Mempawah (Data Resmi 2026)".into(),
                    scope_badge: "Kab. Mempawah".into(),
                    note: "PDRB per kapita ADHB 2025 Rp".to_string() + &fmt_dec(pdrb_kap_25, 2) + " jt mudah terangkat oleh lonjakan satu sektor industri besar.",
                },
                WelfareMeterMetric {
                    label: "Industri vs Pertanian (Q3 y-on-y)".into(),
                    value: format!(
                        "+{}% vs {}%",
                        fmt_dec(
                            ind_row
                                .and_then(|r| r.lpe_2026_q3_yoy_pct)
                                .unwrap_or_else(|| ind_row.map(|r| r.lpe_2026_q2_yoy_pct).unwrap_or(0.0)),
                            2,
                        ),
                        fmt_dec(
                            agri_row
                                .and_then(|r| r.lpe_2026_q3_yoy_pct)
                                .unwrap_or_else(|| agri_row.map(|r| r.lpe_2026_q2_yoy_pct).unwrap_or(0.0)),
                            2,
                        ),
                    ),
                    period: "2026 Q3".into(),
                    source_label: "BPS Kab. Mempawah (PDRB 17 Lapangan Usaha 2026 Q3)".into(),
                    scope_badge: "Kab. Mempawah".into(),
                    note: format!(
                        "Pada Q2 2026: Industri +{}%, Pertanian {}%; pada Q1 2026: Industri +{}%, Pertanian +{}%.",
                        fmt_dec(ind_row.map(|r| r.lpe_2026_q2_yoy_pct).unwrap_or(0.0), 2),
                        fmt_dec(agri_row.map(|r| r.lpe_2026_q2_yoy_pct).unwrap_or(0.0), 2),
                        fmt_dec(ind_row.map(|r| r.lpe_2026_q1_yoy_pct).unwrap_or(0.0), 2),
                        fmt_dec(agri_row.map(|r| r.lpe_2026_q1_yoy_pct).unwrap_or(0.0), 2),
                    ),
                },
            ],
            missing_items: vec![
                "Neraca pendapatan primer neto antardaerah belum dihitung BPS kabupaten (keterbatasan metodologi nasional)".into(),
            ],
        },
        WelfareMeterCard {
            id: "meter-2".into(),
            code: "Meteran 2".into(),
            title: "Dompet Warga & Tekanan Biaya Hidup".into(),
            subtitle: "Mengukur daya beli mayoritas warga, porsi belanja makanan, & distribusi 40%-40%-20%.".into(),
            status: "alert".into(),
            status_label: "Porsi Makanan Melonjak ke 59,55% (2026)".into(),
            takeaway: format!(
                "Porsi belanja makanan 2026 melonjak ke {}% (tertinggi sejak 2018; kelompok 40% terbawah {}% dengan total belanja Rp{} rb/kap/bln). Konsumsi kalori rata-rata {} kkal/hr masih di bawah AKG 2.100 kkal.",
                fmt_dec(engel_v, 2),
                fmt_dec(b40_row.map(|r| r.engel_pct).unwrap_or(64.04), 2),
                fmt_int_id(b40_row.map(|r| r.total_rp / 1000).unwrap_or(821)),
                fmt_dec(kalori_26, 0),
            ),
            metrics: vec![
                WelfareMeterMetric {
                    label: "Pengeluaran Riil per Kapita (IPM)".into(),
                    value: format!("Rp{} rb/thn", fmt_int_id(exp_v.round() as i64)),
                    period: exp_y,
                    source_label: "BPS (Dimensi Standar Hidup Layak IPM)".into(),
                    scope_badge: "Kab. Mempawah".into(),
                    note: format!(
                        "Distribusi Susenas 2026: 40% Terbawah Rp{} rb vs 20% Teratas Rp{} rb/bln (rasio 2,72×; pangsa B40 25,52%).",
                        fmt_int_id(b40_row.map(|r| r.total_rp / 1000).unwrap_or(821)),
                        fmt_int_id(t20_row.map(|r| r.total_rp / 1000).unwrap_or(2230)),
                    ),
                },
                WelfareMeterMetric {
                    label: "Porsi Belanja Makanan Warga".into(),
                    value: format!("{}%", fmt_dec(engel_v, 2)),
                    period: engel_y,
                    source_label: "BPS Mempawah · Statistik Kesra 2026 Tabel 7.1".into(),
                    scope_badge: "Kab. Mempawah".into(),
                    note: "Berbalik naik tajam dari 56,88% (2025) menjadi 59,55% (2026); kelompok 40% terbawah 64,04% (RSE 1,67%).".into(),
                },
                WelfareMeterMetric {
                    label: "Gini, Protein, & Kalori Harian".into(),
                    value: format!("Gini {} · {} g · {} kkal", fmt_dec(gini_v, 3), fmt_dec(prot_v, 2), fmt_dec(kalori_26, 0)),
                    period: format!("{gini_y} / {prot_y}"),
                    source_label: "BPS Mempawah · Statistik Kesra 2026 Tabel 7.2–7.3".into(),
                    scope_badge: "Kab. Mempawah".into(),
                    note: format!(
                        "Protein 40% terbawah {} g/hr vs 20% teratas {} g/hr (RSE 1,82%–2,84%); tangki septik 82,77% · tinja danau/laut 3,17%. Konteks Kalbar Mar 2026: Gini 0,311 & porsi B40 21,77%.",
                        fmt_dec(b40_row.map(|r| r.protein_gram).unwrap_or(49.24), 2),
                        fmt_dec(t20_row.map(|r| r.protein_gram).unwrap_or(77.87), 2),
                    ),
                },
            ],
            missing_items: vec![
                "Median (persentil ke-50) pengeluaran per kapita riil & laju pertumbuhan mikro panel B40".into(),
                "Rasio Palma resmi (10% teratas / 40% terbawah; saat ini tersedia rasio 20%/40% = 1,36× pangsa)".into(),
            ],
        },
        WelfareMeterCard {
            id: "meter-3".into(),
            code: "Meteran 3".into(),
            title: "Kualitas Kerja & Perlindungan Pekerja".into(),
            subtitle: "Mengecek apakah pekerja lokal masuk kerja formal berupah layak atau bertahan di sektor informal.".into(),
            status: "alert".into(),
            status_label: "Informal Naik ke 57,39% (2025)".into(),
            takeaway: format!(
                "TPT turun ke {}% ({}), tetapi Sakernas Agustus {} mencatat pekerja informal naik kembali ke {}% ({} org) dibanding 2024 (51,14%). Pada 2024, {}% bekerja <35 jam/minggu.",
                fmt_dec(tpt_v, 2),
                tpt_y,
                sak_year,
                fmt_dec(sak.informal_pct, 2),
                fmt_int_id(sak.informal_pekerja),
                fmt_dec(m3.sakernas_2024_jam_kerja.as_ref().map(|j| j.kurang_35_pct).unwrap_or(37.60), 2),
            ),
            metrics: vec![
                WelfareMeterMetric {
                    label: "TPT & TPAK Resmi".into(),
                    value: format!("{}% / {}%", fmt_dec(tpt_v, 2), fmt_dec(tpak_v, 2)),
                    period: tpt_y,
                    source_label: "Sakernas BPS".into(),
                    scope_badge: "Kab. Mempawah".into(),
                    note: "TPT turun, tetapi berbarengan dengan naiknya pekerja sektor informal dan pekerja keluarga tak dibayar.".into(),
                },
                WelfareMeterMetric {
                    label: "Pekerja Formal vs Informal".into(),
                    value: format!("{}% vs {}%", fmt_dec(sak.formal_pct, 2), fmt_dec(sak.informal_pct, 2)),
                    period: sak_year.into(),
                    source_label: "BPS Prov. Kalbar · Sakernas Ags 2025 Tabel 3.18.1".into(),
                    scope_badge: "Kab. Mempawah".into(),
                    note: format!("Formal {} dari {} total bekerja; jam kerja <35 jam/mgg (2024): 37,60% (61.310 org).", fmt_int_id(sak.formal_pekerja), fmt_int_id(sak.total_bekerja)),
                },
                WelfareMeterMetric {
                    label: "UMK 2026 Mempawah & Upah Buruh Konteks Kalbar (Ags 2026)".into(),
                    value: format!(
                        "UMK Rp{} · Upah Kalbar Rp{} ({} org jamsos)",
                        fmt_int_id(umk_mempawah),
                        fmt_int_id(m3.upah_kalbar_gender_2026.as_ref().map(|u| u.total_rp).unwrap_or(3_054_244)),
                        m3.jamsos_pekerja_rentan_2025_prov,
                    ),
                    period: "2026 / Ags 2026".into(),
                    source_label: "Disnakertrans Kalbar (SK Gub 1355/NAKERTRAN/2025) & BRS Sakernas Ags 2026".into(),
                    scope_badge: "Pembanding Kalbar".into(),
                    note: "UMK 2026 Mempawah naik +11,9% dari 2025 (Rp2,88 jt, peringkat #5 Kalbar). Konteks Kalbar Ags 2026: upah buruh Rp3,05 jt (P Rp2,59 jt vs L Rp3,28 jt), informal 58,19%, setengah pengangguran 7,95%; UMP Kalbar 2027 ditetapkan Rp3,32 jt (SK 1335/NAKERTRAN/2026).".into(),
                },
            ],
            missing_items: vec![
                "Rincian formal/informal Sakernas 2026 & setengah pengangguran 2025–2026 per kabupaten".into(),
                "Median upah bersih riil buruh kabupaten & kepesertaan aktif penuh BPJS TK (PU/BPU)".into(),
            ],
        },
        WelfareMeterCard {
            id: "meter-4".into(),
            code: "Meteran 4".into(),
            title: "Mobilitas Bawah & Kedalaman Kemiskinan".into(),
            subtitle: "Menjaga agar pengurangan penduduk miskin (P0) juga menurunkan kedalaman (P1) dan merangkul warga rentan.".into(),
            status: "partial".into(),
            status_label: "P0/P1/P2 Lengkap, DTSEN Belum Tersambung".into(),
            takeaway: format!(
                "Kemiskinan P0 turun ke {}% ({} rb jiwa) dengan kedalaman P1 membaik ke {} ({}), namun populasi hampir miskin (1,2–1,5× GK) & graduasi desil belum tersedia.",
                fmt_dec(p0_v, 2),
                fmt_dec(miskin_jiwa, 2),
                fmt_dec(p1_v, 2),
                p0_y,
            ),
            metrics: vec![
                WelfareMeterMetric {
                    label: "Persentase & Jumlah Penduduk Miskin (P0)".into(),
                    value: format!("{}% ({} rb jiwa)", fmt_dec(p0_v, 2), fmt_dec(miskin_jiwa, 2)),
                    period: p0_y.clone(),
                    source_label: "Susenas Maret BPS".into(),
                    scope_badge: "Kab. Mempawah".into(),
                    note: format!("Garis Kemiskinan {}: Rp{}/kap/bln.", p0_y, fmt_int_id(gk_v.round() as i64)),
                },
                WelfareMeterMetric {
                    label: "Kedalaman (P1) & Keparahan (P2)".into(),
                    value: format!("P1 {} · P2 {}", fmt_dec(p1_v, 2), fmt_dec(p2_v, 2)),
                    period: p0_y,
                    source_label: "Susenas Maret BPS".into(),
                    scope_badge: "Kab. Mempawah".into(),
                    note: "Menunjukkan rata-rata jarak pengeluaran warga miskin terhadap garis kemiskinan.".into(),
                },
            ],
            missing_items: vec![
                "Persentase penduduk hampir miskin pada rentang 1,2–1,5× Garis Kemiskinan".into(),
                "Laju naik-kelas Desil 1–3 per triwulan dari DTSEN (wajib agregat bebas BNBA)".into(),
            ],
        },
        WelfareMeterCard {
            id: "meter-5".into(),
            code: "Meteran 5".into(),
            title: "Keadilan Spasial Desa, UMKM, & Pembiayaan".into(),
            subtitle: "Memantau status Indeks Desa, kesenjangan kecamatan, kredit mikro KUR/UMi, & pajak konsumsi lokal.".into(),
            status: "partial".into(),
            status_label: "Indeks Desa 2025 & KUR/UMi Masuk PG".into(),
            takeaway: format!(
                "Indeks Desa 2025 mencatat {}/60 Desa Mandiri ({}%, #2 Kalbar), PBJT Makan-Minum naik +{}% ke Rp{} M, dan debitur pembiayaan mikro 2025 mencapai {} KUR + {} UMi.",
                id25_memp.map(|x| x.mandiri).unwrap_or(53),
                fmt_dec(id25_memp.map(|x| x.mandiri_pct).unwrap_or(88.33), 2),
                fmt_dec(pbjt_mamin.yoy_pct, 2),
                fmt_dec(pbjt_mamin.value_2025_rp / 1_000_000_000.0, 2),
                fmt_int_id(financing_summary.kur_2025_debitur),
                fmt_int_id(financing_summary.umi_2025_debitur),
            ),
            metrics: vec![
                WelfareMeterMetric {
                    label: "Status Indeks Desa 2025 & Gap IDM Kecamatan".into(),
                    value: format!(
                        "{} Mandiri · {} Maju · {} Berkembang",
                        id25_memp.map(|x| x.mandiri).unwrap_or(53),
                        id25_memp.map(|x| x.maju).unwrap_or(5),
                        id25_memp.map(|x| x.berkembang).unwrap_or(2),
                    ),
                    period: "2025 / 2023".into(),
                    source_label: "Satu Data Kalbar (DPMD 2025) & Bapperida (IDM 2023)".into(),
                    scope_badge: "Desa / Kecamatan".into(),
                    note: format!("Gap IDM 2023 Jongkat ({}) vs Sadaniang ({}) = {} poin.", fmt_dec(m5.idm_2023_summary.highest_avg, 4), fmt_dec(m5.idm_2023_summary.lowest_avg, 4), fmt_dec(m5.idm_2023_summary.kecamatan_gap, 4)),
                },
                WelfareMeterMetric {
                    label: "Debitur KUR/UMi & Agen Laku Pandai".into(),
                    value: format!(
                        "{} KUR · {} UMi · {} Agen",
                        fmt_int_id(financing_summary.kur_2025_debitur),
                        fmt_int_id(financing_summary.umi_2025_debitur),
                        fmt_int_id(laku_pandai_series.last().map(|p| p.value as i64).unwrap_or(2853)),
                    ),
                    period: "2025".into(),
                    source_label: "Satu Data Kalbar (Biro Perekonomian)".into(),
                    scope_badge: "Kab. Mempawah".into(),
                    note: format!("Nominal penyaluran KUR 2023 tercatat Rp{} M ({} debitur); inklusi keuangan tumbuh +44% sejak 2022.", fmt_dec(financing_summary.kur_2023_miliar_rp, 2), fmt_int_id(financing_summary.kur_2023_debitur)),
                },
                WelfareMeterMetric {
                    label: "PBJT Makan-Minum & Struktur UMKM SIDT".into(),
                    value: format!(
                        "Rp{} M (+{}%) · {} UMKM",
                        fmt_dec(pbjt_mamin.value_2025_rp / 1_000_000_000.0, 2),
                        fmt_dec(pbjt_mamin.yoy_pct, 1),
                        fmt_int_id(umkm_total),
                    ),
                    period: "2025 / 2024".into(),
                    source_label: "Bapenda Mempawah & Diskop UKM Kalbar".into(),
                    scope_badge: "Kab. Mempawah".into(),
                    note: format!(
                        "{} kec · {} desa/kel ({} KK, {} usaha Wilkerstat). APBDesa 2025 (60 desa): Pendapatan Rp{} M (ADD Rp{} M · DD Rp{} M) & Belanja Rp{} M (RSE 1,41%–2,01%). Podes 2025: {} tanpa bank, {} tanpa pasar, 4 blankspot & 3 jalan non-aspal di Sadaniang. {}",
                        m5.wilkerstat_coverage.kecamatan_count,
                        m5.wilkerstat_coverage.desa_kelurahan_count,
                        fmt_int_id(m5.wilkerstat_coverage.kk_total),
                        fmt_int_id(m5.wilkerstat_coverage.usaha_total),
                        fmt_dec(m5.apbdes_mempawah_2024_2025.as_ref().map(|a| a.pendapatan_anggaran_2025_rp / 1_000_000_000.0).unwrap_or(136.97), 2),
                        fmt_dec(m5.apbdes_mempawah_2024_2025.as_ref().map(|a| a.add_2025_rp / 1_000_000_000.0).unwrap_or(63.32), 2),
                        fmt_dec(m5.apbdes_mempawah_2024_2025.as_ref().map(|a| a.dana_desa_2025_rp / 1_000_000_000.0).unwrap_or(61.54), 2),
                        fmt_dec(m5.apbdes_mempawah_2024_2025.as_ref().map(|a| a.belanja_anggaran_2025_rp / 1_000_000_000.0).unwrap_or(146.76), 2),
                        m5.podes_2025_mempawah.as_ref().map(|p| p.tanpa_bank_desa).unwrap_or(60),
                        m5.podes_2025_mempawah.as_ref().map(|p| p.tanpa_pasar_desa).unwrap_or(45),
                        m5.usaha_mikro_quality_note,
                    ),
                },
            ],
            missing_items: vec![
                "Skor granular 6 dimensi Indeks Desa per-desa (portal SID Kemendesa; ringkasan Podes 2025 sudah aktif)".into(),
                "Omzet UMKM vs usaha besar hasil SE2026, nominal KUR 2024–2025, PBJT 2026+, & komposit IPEI Bappenas".into(),
            ],
        },
        WelfareMeterCard {
            id: "meter-6".into(),
            code: "Rem Pengaman".into(),
            title: "Daya Dukung Lingkungan & Harga Pangan".into(),
            subtitle: "Guardrail agar pertumbuhan ekonomi tidak memakan kualitas ekologi dan keterjangkauan pangan pokok.".into(),
            status: "alert".into(),
            status_label: "SP2KP Aktif s.d. 7 Des 2026 · Beras & Cabai di Atas HET/HAP".into(),
            takeaway: format!(
                "IKLH 2025 melandai ke {} poin (dari {} pada 2024) dan produksi beras turun {}% menjadi {} ton ({}). Pantauan harian SP2KP Pasar Sebukit Rama (aktif via endpoint publik /trx/harga-harian, {} komoditas) menunjukkan Beras Medium Rp{}, Beras Premium Rp{}, dan Cabai Keriting Rp{} menembus batas HET/HAP.",
                fmt_dec(iklh_v, 2),
                fmt_dec(iklh_prev, 2),
                fmt_dec(beras_drop_pct, 1),
                fmt_int_id(beras_v.round() as i64),
                beras_y,
                m6.sp2kp_sebukit_rama_latest.as_ref().map(|s| s.total_commodities).unwrap_or(45),
                fmt_int_id(m6.sp2kp_sebukit_rama_latest.as_ref().map(|s| s.beras_medium_rp).unwrap_or(14_500)),
                fmt_int_id(m6.sp2kp_sebukit_rama_latest.as_ref().map(|s| s.beras_premium_rp).unwrap_or(16_500)),
                fmt_int_id(m6.sp2kp_sebukit_rama_latest.as_ref().map(|s| s.cabai_merah_keriting_rp).unwrap_or(70_000)),
            ),
            metrics: vec![
                WelfareMeterMetric {
                    label: "Harga Harian Pasar Sebukit Rama (SP2KP Publik)".into(),
                    value: format!(
                        "Beras Med Rp{} · Prem Rp{} · Cabai Rp{}",
                        fmt_int_id(m6.sp2kp_sebukit_rama_latest.as_ref().map(|s| s.beras_medium_rp).unwrap_or(14_500)),
                        fmt_int_id(m6.sp2kp_sebukit_rama_latest.as_ref().map(|s| s.beras_premium_rp).unwrap_or(16_500)),
                        fmt_int_id(m6.sp2kp_sebukit_rama_latest.as_ref().map(|s| s.cabai_merah_keriting_rp).unwrap_or(70_000)),
                    ),
                    period: m6.sp2kp_sebukit_rama_latest.as_ref().map(|s| s.date.clone()).unwrap_or_else(|| "2026-12-07".into()),
                    source_label: "SP2KP Kemendag API Publik (/trx/harga-harian pasar_id=517)".into(),
                    scope_badge: "Kab. Mempawah".into(),
                    note: format!(
                        "Seri penuh 2024–2026 aktif (32.983 baris · 707 hari pasar · {} komoditas harian tanpa token): Cabai Rawit Rp{}, Gula Curah Rp{}, Telur Rp{} melampaui HAP; Beras SPHP Rp{} & Minyakita Rp{} terkendali.",
                        m6.sp2kp_sebukit_rama_latest.as_ref().map(|s| s.total_commodities).unwrap_or(45),
                        fmt_int_id(m6.sp2kp_sebukit_rama_latest.as_ref().map(|s| s.cabai_rawit_merah_rp).unwrap_or(65_000)),
                        fmt_int_id(m6.sp2kp_sebukit_rama_latest.as_ref().map(|s| s.gula_curah_rp).unwrap_or(18_500)),
                        fmt_int_id(m6.sp2kp_sebukit_rama_latest.as_ref().map(|s| s.telur_ayam_ras_rp).unwrap_or(31_000)),
                        fmt_int_id(m6.sp2kp_sebukit_rama_latest.as_ref().map(|s| s.beras_sphp_rp).unwrap_or(12_000)),
                        fmt_int_id(m6.sp2kp_sebukit_rama_latest.as_ref().map(|s| s.minyakita_rp).unwrap_or(15_700)),
                    ),
                },
                WelfareMeterMetric {
                    label: "Indeks Kualitas Lingkungan Hidup (IKLH)".into(),
                    value: format!("{} poin", fmt_dec(iklh_v, 2)),
                    period: iklh_y,
                    source_label: "SIPD e-Walidata Kab. Mempawah".into(),
                    scope_badge: "Kab. Mempawah".into(),
                    note: "Turun -0,68 poin pada 2025 dibanding 2024 (67,98).".into(),
                },
                WelfareMeterMetric {
                    label: "Produksi Beras KSA".into(),
                    value: format!("{} ton", fmt_int_id(beras_v.round() as i64)),
                    period: beras_y,
                    source_label: "KSA BPS Kab. Mempawah".into(),
                    scope_badge: "Kab. Mempawah".into(),
                    note: "Turun berturut dari 37.308 ton (2024) ke 25.066 ton (2025).".into(),
                },
                WelfareMeterMetric {
                    label: "Inflasi Pendekatan & NTP Konteks Provinsi".into(),
                    value: format!(
                        "Pontianak {}% · NTP {}",
                        fmt_dec(m6.inflasi_yoy_terakhir.kota_pontianak_yoy_pct, 2),
                        fmt_dec(latest_ntp.map(|p| p.value).unwrap_or(0.0), 2),
                    ),
                    period: m6.inflasi_yoy_terakhir.period.clone(),
                    source_label: "BPS Prov. Kalimantan Barat".into(),
                    scope_badge: "Konteks Provinsi".into(),
                    note: format!(
                        "Kalbar YoY {}%. Hanya representatif tingkat provinsi/kota IHK, bukan kabupaten.",
                        fmt_dec(m6.inflasi_yoy_terakhir.kalbar_yoy_pct, 2),
                    ),
                },
            ],
            missing_items: vec![
                "Perluasan titik pantau harga harian pasar kecamatan pedalaman (SP2KP saat ini baru mencakup 1 pasar: Sebukit Rama) & rilis resmi IPH kabupaten".into(),
            ],
        },
    ];

    let traps = vec![
        WelfareMethodTrap {
            id: "trap-prov-kab".into(),
            title: "Jangan Memaksa Indikator Provinsi Turun ke Kabupaten".into(),
            rule: "IHK resmi hanya terbit untuk kota IHK terpilih, sementara NTP/NTN dan Indeks Kebahagiaan (SPTK) dirancang representatif di level provinsi.".into(),
            example: "Di portal ini, NTP Kalimantan Barat (174,71 pada Nov 2026) dan inflasi Kota Pontianak (3,03% YoY) selalu berlabel Konteks Provinsi, terpisah dari seri Kab. Mempawah.".to_string(),
        },
        WelfareMethodTrap {
            id: "trap-rse".into(),
            title: "Batas Sampling Error (RSE) pada Pemecahan Sel Kecil".into(),
            rule: "Memecah sampel Susenas atau Sakernas satu kabupaten menjadi 10 desil atau per kecamatan langsung menaikkan Relative Standard Error (RSE) melewati batas laik publikasi.".into(),
            example: "Gunakan Susenas/Sakernas untuk agregat kabupaten, lalu sandingkan dengan data cakupan penuh desa/kecamatan atau agregat aman DTSEN serta Small Area Estimation.".to_string(),
        },
        WelfareMethodTrap {
            id: "trap-wealth-bias".into(),
            title: "Bias Under-Reporting Kelompok Berpengeluaran Teratas".into(),
            rule: "Susenas mencatat pengeluaran konsumsi, bukan aset atau tabungan, sehingga konsumsi 10% rumah tangga teratas cenderung tercatat lebih rendah dari kondisi riil.".into(),
            example: "Rasio Gini 0,257 (2025) tetap disandingkan dengan share PK-RT (52,74% di 2026 Q3), PBJT konsumsi, dan tenaga kerja formal agar kesenjangan riil tidak terbaca terlalu datar.".to_string(),
        },
    ];

    let roadmap_gaps = vec![
        WelfareRoadmapGap {
            id: "gap-susenas-median".into(),
            meter_label: "Meteran 2 & 4".into(),
            indicator_title: "Median pengeluaran riil, pertumbuhan panel B40, Rasio Palma (10%/40%), & populasi hampir miskin (1,2–1,5× GK)".into(),
            status_label: "Distribusi 40%-40%-20% & porsi makanan 2026 masuk; median & Palma menyusul".into(),
            target_window: "Triwulan I 2027".into(),
            source_plan: "Tabulasi mikro Susenas BPS Kab. Mempawah dengan guard RSE <= 25%.".into(),
            action_url: "/peta-jalan".into(),
        },
        WelfareRoadmapGap {
            id: "gap-sakernas-bpjs".into(),
            meter_label: "Meteran 3".into(),
            indicator_title: "Sakernas 2026 (formal/informal, median upah riil, setengah pengangguran 2025–2026) & kepesertaan penuh BPJS TK".into(),
            status_label: "Sakernas 2024–2025, jam kerja 2024, & UMK 2025 masuk; Sakernas 2026 menyusul".into(),
            target_window: "Triwulan I 2027".into(),
            source_plan: "BPS Kab. Mempawah & pertukaran agregat non-PII BPJS TK / Disnaker.".into(),
            action_url: "/peta-jalan".into(),
        },
        WelfareRoadmapGap {
            id: "gap-dtsen".into(),
            meter_label: "Meteran 4".into(),
            indicator_title: "Laju naik-kelas desil keluarga (graduation rate Desil 1–3) berbasis DTSEN triwulanan".into(),
            status_label: "Agregat DTSEN Desil 1 Versi 5 (67 desa/kel, 9 kec, 14 kab/kota Kalbar) aktif di PostgreSQL; laju naik-kelas panel triwulanan menyusul".into(),
            target_window: "Triwulan II 2027".into(),
            source_plan: "Dashboard DTSEN Kemenko Pemberdayaan Masyarakat (otomatis via sensor versi_data) & agregasi tertutup ruang aman data mikro (Inpres 4/2025, 0 data individu keluar).".into(),
            action_url: "/peta-jalan".into(),
        },
        WelfareRoadmapGap {
            id: "gap-indeks-desa".into(),
            meter_label: "Meteran 5".into(),
            indicator_title: "Skor granular 6 dimensi Indeks Desa per-desa (2025–2026)".into(),
            status_label: "Rekap status ID 2025 & Podes 2025 sudah masuk PG; skor 6 dimensi per-desa menunggu SID".into(),
            target_window: "Triwulan I–II 2027".into(),
            source_plan: "Portal SID Kemendesa (saat ini API lama SSL expired) & DPMD Mempawah.".into(),
            action_url: "/peta-jalan".into(),
        },
        WelfareRoadmapGap {
            id: "gap-se2026-kur".into(),
            meter_label: "Meteran 5".into(),
            indicator_title: "Omzet UMKM vs usaha besar (SE2026), nominal KUR 2024–2025, PBJT 2026+, & komposit IPEI Bappenas".into(),
            status_label: "Debitur KUR/UMi 2025, Laku Pandai, & KBLI SIDT sudah masuk PG".into(),
            target_window: "Triwulan II–III 2027".into(),
            source_plan: "Agregat non-PII SE2026, OJK, Bapenda 2026+, & kalkulator IPEI (portal Bappenas offline).".into(),
            action_url: "/peta-jalan".into(),
        },
        WelfareRoadmapGap {
            id: "gap-iph-sp2kp".into(),
            meter_label: "Rem Pengaman".into(),
            indicator_title: "Perluasan pantauan harga pasar pedalaman & rilis resmi IPH kabupaten".into(),
            status_label: "SP2KP Pasar Sebukit Rama (45 komoditas) aktif via /trx/harga-harian; endpoint /report/* 401 & pasar pedalaman belum terpantau".into(),
            target_window: "Triwulan I 2027".into(),
            source_plan: "Integrasi harian SP2KP (/trx/harga-harian) + perluasan pasar kecamatan oleh Disperindagnaker Mempawah.".into(),
            action_url: "/peta-jalan".into(),
        },
    ];

    Ok(WelfareDashboardReport {
        generated_date: snap.generated_date,
        ref_area_name: snap.ref_area_name,
        provenance_note: snap.provenance_note,
        headline_verdict: WelfareHeadlineVerdict {
            status: "warning".into(),
            status_label: "Sinyal Peringatan: Ekonomi Naik, Belanja Warga Tertinggal (s.d. 2026 Q3)".into(),
            title: "PDRB 2025 (+8,24%) & 2026 Q3 (+7,67%) Melaju, Belanja Warga Tertinggal (+4,65%)".into(),
            summary: "Data BPS triwulanan 2026 terbaru yang baru ditarik ke PostgreSQL mempertegas pola 2025: saat Industri Pengolahan tumbuh di atas 40–58%, pertumbuhan Konsumsi Rumah Tangga (PK-RT) melambat ke +3,86% (Q2) dan +4,65% (Q3), membuat porsi konsumsi warga dalam PDRB menyusut ke 52,74%.".into(),
            decision_rule: "Aturan baca 5+1: PDRB tinggi + Meteran Dompet Warga & Kualitas Kerja tertinggal = alarm evaluasi vokasi tenaga kerja lokal, kemitraan rantai pasok UMKM, dan pengendalian harga pangan.".to_string(),
        },
        available_count: 36,
        gap_count: roadmap_gaps.len(),
        meters,
        enclave_series,
        quarterly_2026: m1.quarterly_2026_expenditure.clone(),
        quarterly_series: if m1.quarterly_series_2023_2026.is_empty() {
            m1.quarterly_2026_expenditure.clone()
        } else {
            m1.quarterly_series_2023_2026.clone()
        },
        wallet_series,
        nutrition_series,
        poverty_series,
        employment_breakdown,
        umk_benchmark,
        umk_history: m3.umk_mempawah_history.clone(),
        village_disparity,
        indeks_desa_2025_kalbar: m5.indeks_desa_2025_kalbar_rank.clone(),
        pbjt_comparison: pbjt_rows,
        umkm_sectors,
        laku_pandai_series,
        financing_summary,
        guardrail_series,
        distribusi_2026: m2.distribusi_pengeluaran_2026.clone(),
        sakernas_trend: m3.sakernas_formal_informal_trend.clone(),
        jam_kerja_2024: m3.sakernas_2024_jam_kerja.clone(),
        podes_2025: m5.podes_2025_mempawah.clone(),
        hunian_2026: m2.susenas_2026_hunian.clone(),
        gini_b40_kalbar_mar2026: m2.gini_b40_kalbar_mar2026.clone(),
        kalbar_naker_upah_context: m3.kalbar_prov_2024_2026_context.clone(),
        upah_kalbar_gender_2026: m3.upah_kalbar_gender_2026.clone(),
        apbdes_mempawah: m5.apbdes_mempawah_2024_2025.clone(),
        apbdes_history: m5.apbdes_history_2022_2025.clone(),
        sp2kp_monthly_series: m6.sp2kp_sebukit_rama_monthly_2024_2026.clone(),
        dtsen_live: None,
        external_pressure_live: None,
        macro_targets_2030: None,
        traps,
        roadmap_gaps,
    })
}

/// Live-PG-backed welfare dashboard loader: overlays fresh SP2KP Pasar Sebukit Rama prices &
/// 36-month rolling series plus live Kemenko PM DTSEN Desil 1 aggregates directly from
/// PostgreSQL `observations` (gracefully falling back to the curated JSON snapshot when offline).
pub async fn load_welfare_dashboard_report_live(
    repo_root: &Path,
    store: Option<&crate::store::CentralStore>,
) -> SinResult<WelfareDashboardReport> {
    let mut report = load_welfare_dashboard_report(repo_root)?;
    if let Ok(targets) = crate::load_mempawah_macro_targets_live(repo_root, store).await {
        report.macro_targets_2030 = Some(targets);
    }
    let Some(st) = store else {
        return Ok(report);
    };

    if let Ok(Some(live)) = crate::sp2kp_sync::query_sp2kp_live_summary(st).await {
        if !live.monthly_series.is_empty() {
            report.sp2kp_monthly_series = live.monthly_series;
        }

        if let Some(m6) = report.meters.iter_mut().find(|m| m.id == "meter-6") {
            let bm = live.beras_medium_rp.unwrap_or(14_500);
            let bp = live.beras_premium_rp.unwrap_or(16_500);
            let cm = live.cabai_merah_keriting_rp.unwrap_or(70_000);
            let cr = live.cabai_rawit_merah_rp.unwrap_or(65_000);
            let gl = live.gula_curah_rp.unwrap_or(18_500);
            let tl = live.telur_ayam_ras_rp.unwrap_or(31_000);
            let sp = live.beras_sphp_rp.unwrap_or(12_000);
            let mk = live.minyakita_rp.unwrap_or(15_700);

            m6.status_label = format!(
                "SP2KP Live PG s.d. {} · Beras & Cabai di Atas HET/HAP",
                live.latest_date
            );
            if let Some(metric) = m6.metrics.first_mut() {
                metric.value = format!(
                    "Beras Med Rp{} · Prem Rp{} · Cabai Rp{}",
                    fmt_int_id(bm),
                    fmt_int_id(bp),
                    fmt_int_id(cm),
                );
                metric.period = live.latest_date.clone();
                metric.note = format!(
                    "Live PostgreSQL ({} baris · {} hari pasar · {} komoditas harian otomatis): Cabai Rawit Rp{}, Gula Curah Rp{}, Telur Rp{}; Beras SPHP Rp{} & Minyakita Rp{}.",
                    fmt_int_id(live.history_total_rows),
                    fmt_int_id(live.history_market_days),
                    live.total_commodities,
                    fmt_int_id(cr),
                    fmt_int_id(gl),
                    fmt_int_id(tl),
                    fmt_int_id(sp),
                    fmt_int_id(mk),
                );
            }
        }
    }

    if let Ok(Some(mut dtsen)) = crate::query_dtsen_mempawah_live(st).await {
        let muatan_map = crate::load_mempawah_desa_muatan(repo_root);
        let enrich = |v: &mut crate::DtsenPriorityVillageRow| {
            if let Some(m) = muatan_map.get(&v.bps_code) {
                v.wilkerstat_kk = m.wilkerstat_kk;
                v.sls_count = m.sls_count;
                if m.wilkerstat_kk > 0 {
                    v.desil1_rate_pct =
                        Some(((v.keluarga as f64 / m.wilkerstat_kk as f64) * 1000.0).round() / 10.0);
                }
            }
        };
        for v in &mut dtsen.all_villages {
            enrich(v);
        }
        for v in &mut dtsen.priority_villages {
            enrich(v);
        }
        report.available_count += 3;
        if let Some(m4) = report.meters.iter_mut().find(|m| m.id == "meter-4") {
            let rank_txt = dtsen
                .mempawah_kalbar_rank
                .map(|r| format!("peringkat #{r}/{} Kab/Kota Kalbar", dtsen.kalbar_ranking.len()))
                .unwrap_or_else(|| "se-Kalbar".into());
            let prog0 = dtsen
                .convergence_ladder
                .first()
                .map(|c| c.keluarga)
                .unwrap_or(0);
            m4.status_label = format!(
                "P0/P1/P2 & DTSEN Desil 1 Live ({} Desa · {})",
                dtsen.villages_covered, dtsen.updated_date
            );
            m4.metrics.push(WelfareMeterMetric {
                label: "Keluarga & Penduduk Desil 1 (DTSEN Live)".into(),
                value: format!(
                    "{} KK · {} jiwa",
                    fmt_int_id(dtsen.total_keluarga_mempawah),
                    fmt_int_id(dtsen.total_penduduk_mempawah),
                ),
                period: dtsen.updated_date.clone(),
                source_label: "Kemenko Pemberdayaan Masyarakat · Dashboard DTSEN Desil 1 (PostgreSQL Live)".into(),
                scope_badge: format!("{} Desa · 9 Kecamatan", dtsen.villages_covered),
                note: format!(
                    "Agregat bebas data individu (versi {}, {}): {} KK belum terima 1 pun program bantuan, {} lansia, & {} disabilitas di {} desa/kelurahan.",
                    dtsen.versi_data,
                    rank_txt,
                    fmt_int_id(prog0),
                    fmt_int_id(dtsen.total_lansia_mempawah),
                    fmt_int_id(dtsen.total_disabilitas_mempawah),
                    dtsen.villages_covered,
                ),
            });
        }
        report.dtsen_live = Some(dtsen);
    }

    if let Ok(Some(ext)) = crate::query_welfare_external_pressure_live(st).await {
        report.available_count += 4;
        if let (Some(val), Some(per), Some(note)) = (
            ext.meter2_summary_value.as_ref(),
            ext.meter2_summary_period.as_ref(),
            ext.meter2_summary_note.as_ref(),
        ) {
            if let Some(m2) = report.meters.iter_mut().find(|m| m.id == "meter-2") {
                m2.metrics.push(WelfareMeterMetric {
                    label: "Tekanan Biaya Hidup Eksternal (Kurs & Beras Dunia)".into(),
                    value: val.clone(),
                    period: per.clone(),
                    source_label: "ECB/Frankfurter, World Bank Pink Sheet, & BIS SDMX (PostgreSQL Live)".into(),
                    scope_badge: "Sinyal Global".into(),
                    note: note.clone(),
                });
            }
        }
        if let (Some(val), Some(per), Some(note)) = (
            ext.meter6_summary_value.as_ref(),
            ext.meter6_summary_period.as_ref(),
            ext.meter6_summary_note.as_ref(),
        ) {
            if let Some(m6) = report.meters.iter_mut().find(|m| m.id == "meter-6") {
                m6.metrics.push(WelfareMeterMetric {
                    label: "Peringatan Dini Iklim & Cuaca 9 Kecamatan".into(),
                    value: val.clone(),
                    period: per.clone(),
                    source_label: "NOAA CPC (ENSO) & BMKG Prakiraan 9 Kecamatan (PostgreSQL Live)".into(),
                    scope_badge: "9 Kecamatan Mempawah".into(),
                    note: note.clone(),
                });
            }
        }
        report.external_pressure_live = Some(ext);
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn welfare_report_loads_without_internal_jargon_and_has_6_meters() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..");
        let report = load_welfare_dashboard_report(&root).expect("welfare snapshot loads");
        assert_eq!(report.meters.len(), 6);
        assert!(report.enclave_series.len() >= 15);
        assert_eq!(report.quarterly_2026.len(), 3);
        assert!(report.quarterly_series.len() >= 15);
        assert!(report.wallet_series.len() >= 17);
        assert!(report.nutrition_series.len() >= 17);
        assert!(report.poverty_series.len() >= 18);
        assert_eq!(report.village_disparity.len(), 9);
        assert_eq!(report.distribusi_2026.len(), 3);
        assert!(report.sakernas_trend.len() >= 15);
        assert!(report.jam_kerja_2024.is_some());
        assert!(report.podes_2025.is_some());
        assert!(report.hunian_2026.is_some());
        assert!(report.gini_b40_kalbar_mar2026.is_some());
        assert!(report.kalbar_naker_upah_context.len() >= 16);
        assert!(report.upah_kalbar_gender_2026.is_some());
        assert_eq!(report.sp2kp_monthly_series.len(), 36);
        assert!(report.apbdes_mempawah.is_some());
        assert!(report.apbdes_history.len() >= 4);
        assert!(!report.umk_benchmark.is_empty());
        assert!(report.umk_history.len() >= 8);
        assert!(!report.indeks_desa_2025_kalbar.is_empty());
        assert!(!report.roadmap_gaps.is_empty());

        for meter in &report.meters {
            for metric in &meter.metrics {
                assert!(
                    !metric.source_label.trim().is_empty(),
                    "welfare metric {} must declare non-empty source_label",
                    metric.label
                );
            }
        }
        for gap in &report.roadmap_gaps {
            assert!(
                !gap.source_plan.trim().is_empty(),
                "welfare gap {} must declare non-empty source_plan",
                gap.id
            );
        }

        let json = serde_json::to_string(&report).expect("serialize welfare report");
        assert!(!json.contains("PH-012"));
        assert!(!json.contains("bps.6104"));
        assert!(!json.contains("dssd."));

        // Anti-jargon check on user-facing display fields
        let mut display_texts: Vec<&str> = vec![
            &report.provenance_note,
            &report.headline_verdict.status_label,
            &report.headline_verdict.title,
            &report.headline_verdict.summary,
            &report.headline_verdict.decision_rule,
        ];
        for m in &report.meters {
            display_texts.extend([
                m.title.as_str(),
                m.subtitle.as_str(),
                m.status_label.as_str(),
                m.takeaway.as_str(),
            ]);
            for x in &m.metrics {
                display_texts.extend([x.label.as_str(), x.source_label.as_str(), x.note.as_str()]);
            }
        }
        for g in &report.roadmap_gaps {
            display_texts.extend([
                g.indicator_title.as_str(),
                g.status_label.as_str(),
                g.source_plan.as_str(),
            ]);
        }
        let joined = display_texts.join("\n").to_lowercase();
        for banned in [
            "enklave",
            "divergensi",
            "engel's share",
            "lokus",
            "proksi",
            "outlier",
            "live ingest",
            "di hulu",
        ] {
            assert!(
                !joined.contains(banned),
                "welfare display copy must not contain rare jargon '{banned}'"
            );
        }
    }
}
