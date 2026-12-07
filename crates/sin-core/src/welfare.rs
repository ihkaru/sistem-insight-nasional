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
    pub village_disparity: Vec<KecamatanIdmPoint>,
    pub pbjt_comparison: Vec<PbjtCompareRow>,
    pub traps: Vec<WelfareMethodTrap>,
    pub roadmap_gaps: Vec<WelfareRoadmapGap>,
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

#[derive(Debug, Clone, Serialize)]
pub struct KecamatanIdmPoint {
    pub kecamatan: String,
    pub desa_count: usize,
    pub avg_idm: f64,
    pub min_idm: f64,
    pub max_idm: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PbjtCompareRow {
    pub label: String,
    pub value_2024_rp: f64,
    pub value_2025_rp: f64,
    pub yoy_pct: f64,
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
}

#[derive(Debug, Deserialize)]
struct SectoralRowRaw {
    sector_name: String,
    lpe_2026_q1_yoy_pct: f64,
    lpe_2026_q2_yoy_pct: f64,
}

#[derive(Debug, Deserialize)]
struct Meter2Raw {
    pengeluaran_riil_ribu_rp_tahun: BTreeMap<String, f64>,
    engel_food_share_pct: BTreeMap<String, f64>,
    gini_ratio: BTreeMap<String, f64>,
    protein_gram_kapita_hari: BTreeMap<String, f64>,
}

#[derive(Debug, Deserialize)]
struct Meter3Raw {
    tpt_pct: BTreeMap<String, f64>,
    tpak_pct: BTreeMap<String, f64>,
    sakernas_2023_employment_structure: Sakernas2023Raw,
}

#[derive(Debug, Deserialize)]
struct Sakernas2023Raw {
    total_bekerja: i64,
    formal_pekerja: i64,
    formal_pct: f64,
    informal_pekerja: i64,
    informal_pct: f64,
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
}

#[derive(Debug, Deserialize)]
struct IdmSummaryRaw {
    highest_kecamatan: String,
    highest_avg: f64,
    lowest_kecamatan: String,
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
    let sak = &m3.sakernas_2023_employment_structure;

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

    let meters = vec![
        WelfareMeterCard {
            id: "meter-1".into(),
            code: "Meteran 1".into(),
            title: "Produksi & Deteksi Enklave".into(),
            subtitle: "Memisahkan lonjakan output korporasi/konstruksi dari belanja rumah tangga lokal.".into(),
            status: "alert".into(),
            status_label: "Sinyal Divergensi Terdeteksi".into(),
            takeaway: format!(
                "Pada 2025, PDRB tumbuh +{}% sementara Konsumsi Rumah Tangga (PK-RT) hanya +{}% (selisih +{} pp) dan porsinya menyusut dari {}% (2022) ke {}% (2025).",
                fmt_dec(pdrb_25, 2),
                fmt_dec(pkrt_25, 2),
                fmt_dec(m1.divergence_pp_2025, 2),
                fmt_dec(pkrt_sh_22, 2),
                fmt_dec(pkrt_sh_25, 2),
            ),
            metrics: vec![
                WelfareMeterMetric {
                    label: "Pertumbuhan PDRB vs PK-RT".into(),
                    value: format!("+{}% vs +{}%", fmt_dec(pdrb_25, 2), fmt_dec(pkrt_25, 2)),
                    period: "2025".into(),
                    source_label: "BPS Kab. Mempawah (PDRB Pengeluaran)".into(),
                    scope_badge: "Kabupaten".into(),
                    note: format!("Porsi PK-RT turun {} pp sejak 2022 pasca lonjakan PMTB +{}% di 2024.", fmt_dec(m1.pkrt_share_drop_2022_to_2025_pp, 2), fmt_dec(pmtb_24, 2)),
                },
                WelfareMeterMetric {
                    label: "PDRB per Kapita ADHB".into(),
                    value: format!("Rp{} jt", fmt_dec(pdrb_kap_25, 2)),
                    period: "2025".into(),
                    source_label: "BPS Kab. Mempawah".into(),
                    scope_badge: "Kabupaten".into(),
                    note: "Rata-rata teritori sangat sensitif terhadap outlier proyek besar.".into(),
                },
                WelfareMeterMetric {
                    label: "Industri vs Pertanian (Q2 y-on-y)".into(),
                    value: format!(
                        "+{}% vs {}%",
                        fmt_dec(ind_row.map(|r| r.lpe_2026_q2_yoy_pct).unwrap_or(0.0), 2),
                        fmt_dec(agri_row.map(|r| r.lpe_2026_q2_yoy_pct).unwrap_or(0.0), 2),
                    ),
                    period: "2026 Q2".into(),
                    source_label: "BPS Kab. Mempawah (PDRB Triwulanan)".into(),
                    scope_badge: "Kabupaten".into(),
                    note: format!(
                        "Pada Q1 2026: Industri +{}%, Pertanian +{}%, Konstruksi terkontraksi.",
                        fmt_dec(ind_row.map(|r| r.lpe_2026_q1_yoy_pct).unwrap_or(0.0), 2),
                        fmt_dec(agri_row.map(|r| r.lpe_2026_q1_yoy_pct).unwrap_or(0.0), 2),
                    ),
                },
            ],
            missing_items: vec![
                "Neraca pendapatan primer neto antardaerah belum dihitung BPS kabupaten (diakui sebagai keterbatasan metodologi nasional)".into(),
                "PDRB Pengeluaran triwulan 2026 Q1–Q2 (saat ini baru tersedia s.d. 2025 Q4)".into(),
            ],
        },
        WelfareMeterCard {
            id: "meter-2".into(),
            code: "Meteran 2".into(),
            title: "Dompet Warga & Tekanan Biaya Hidup".into(),
            subtitle: "Mengukur daya beli mayoritas warga, porsi pangan (Engel's share), & ketimpangan.".into(),
            status: "partial".into(),
            status_label: "Sebagian Tersedia + 3 Celah Hulu".into(),
            takeaway: format!(
                "Pengeluaran riil per kapita naik ke Rp{} rb/thn ({}), namun porsi belanja makanan masih {}% ({}) sehingga mayoritas anggaran rumah tangga sensitif harga pangan.",
                fmt_int_id(exp_v.round() as i64),
                exp_y,
                fmt_dec(engel_v, 2),
                engel_y,
            ),
            metrics: vec![
                WelfareMeterMetric {
                    label: "Pengeluaran Riil per Kapita".into(),
                    value: format!("Rp{} rb/thn", fmt_int_id(exp_v.round() as i64)),
                    period: exp_y,
                    source_label: "BPS (Dimensi Standar Hidup Layak IPM)".into(),
                    scope_badge: "Kabupaten".into(),
                    note: "Angka disesuaikan PPP/daya beli, tetapi masih berupa rata-rata/mean.".into(),
                },
                WelfareMeterMetric {
                    label: "Porsi Pengeluaran Pangan (Engel's Share)".into(),
                    value: format!("{}%", fmt_dec(engel_v, 2)),
                    period: engel_y,
                    source_label: "Susenas BPS (Makanan vs Non-Makanan)".into(),
                    scope_badge: "Kabupaten".into(),
                    note: "Naik dibanding 2021 (54,04%) dan 2022 (55,22%); data 2024–2026 menyusul.".into(),
                },
                WelfareMeterMetric {
                    label: "Rasio Gini & Konsumsi Protein".into(),
                    value: format!("Gini {} · {} g/hr", fmt_dec(gini_v, 3), fmt_dec(prot_v, 2)),
                    period: format!("{gini_y} / {prot_y}"),
                    source_label: "Susenas BPS".into(),
                    scope_badge: "Kabupaten".into(),
                    note: "Rasio Gini rentan bias under-reporting rumah tangga 10% teratas.".into(),
                },
            ],
            missing_items: vec![
                "Median pengeluaran per kapita riil & pertumbuhan 40% terbawah (shared prosperity)".into(),
                "Rasio Palma (rasio 10% teratas terhadap 40% terbawah)".into(),
                "Pembaruan porsi pengeluaran pangan (Engel's share) 2024–2026".into(),
            ],
        },
        WelfareMeterCard {
            id: "meter-3".into(),
            code: "Meteran 3".into(),
            title: "Kualitas Kerja & Perlindungan Pekerja".into(),
            subtitle: "Mengecek apakah pekerja lokal masuk kerja formal berupah layak atau bertahan di sektor informal.".into(),
            status: "partial".into(),
            status_label: "Dominasi Informal (55,57% pd 2023)".into(),
            takeaway: format!(
                "TPT turun ke {}% ({}), tetapi Sakernas terakhir yang terarsip penuh (2023) mencatat {}% pekerja masih berada di sektor informal ({} orang).",
                fmt_dec(tpt_v, 2),
                tpt_y,
                fmt_dec(sak.informal_pct, 2),
                fmt_int_id(sak.informal_pekerja),
            ),
            metrics: vec![
                WelfareMeterMetric {
                    label: "TPT & TPAK Resmi".into(),
                    value: format!("{}% / {}%", fmt_dec(tpt_v, 2), fmt_dec(tpak_v, 2)),
                    period: tpt_y,
                    source_label: "Sakernas BPS".into(),
                    scope_badge: "Kabupaten".into(),
                    note: "TPT rendah dapat menyembunyikan pekerjaan paruh waktu berupah rendah.".into(),
                },
                WelfareMeterMetric {
                    label: "Proporsi Pekerja Formal vs Informal".into(),
                    value: format!("{}% vs {}%", fmt_dec(sak.formal_pct, 2), fmt_dec(sak.informal_pct, 2)),
                    period: "2023".into(),
                    source_label: "Sakernas BPS Kab. Mempawah".into(),
                    scope_badge: "Kabupaten".into(),
                    note: format!("Formal {} dari {} total penduduk bekerja.", fmt_int_id(sak.formal_pekerja), fmt_int_id(sak.total_bekerja)),
                },
            ],
            missing_items: vec![
                "Pembaruan struktur formal vs informal Sakernas 2024–2026".into(),
                "Median upah bersih riil buruh/karyawan kabupaten".into(),
                "Tingkat setengah pengangguran & kepesertaan aktif BPJS Ketenagakerjaan (PU/BPU)".into(),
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
                    scope_badge: "Kabupaten".into(),
                    note: format!("Garis Kemiskinan {}: Rp{}/kap/bln.", p0_y, fmt_int_id(gk_v.round() as i64)),
                },
                WelfareMeterMetric {
                    label: "Kedalaman (P1) & Keparahan (P2)".into(),
                    value: format!("P1 {} · P2 {}", fmt_dec(p1_v, 2), fmt_dec(p2_v, 2)),
                    period: p0_y,
                    source_label: "Susenas Maret BPS".into(),
                    scope_badge: "Kabupaten".into(),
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
            title: "Keadilan Spasial Desa, UMKM, & PBJT".into(),
            subtitle: "Memantau kesenjangan antar-kecamatan/desa dan denyut rantai pasok UMKM & pajak konsumsi lokal.".into(),
            status: "partial".into(),
            status_label: "Gap Kecamatan 0,244 Poin + PBJT Naik".into(),
            takeaway: format!(
                "IDM 2023 mencatat jarak rata-rata {} ({}) terhadap {} ({}) sebesar {} poin, sementara PBJT Makan & Minum naik +{}% menjadi Rp{} M (2025).",
                m5.idm_2023_summary.highest_kecamatan,
                fmt_dec(m5.idm_2023_summary.highest_avg, 4),
                m5.idm_2023_summary.lowest_kecamatan,
                fmt_dec(m5.idm_2023_summary.lowest_avg, 4),
                fmt_dec(m5.idm_2023_summary.kecamatan_gap, 4),
                fmt_dec(pbjt_mamin.yoy_pct, 2),
                fmt_dec(pbjt_mamin.value_2025_rp / 1_000_000_000.0, 2),
            ),
            metrics: vec![
                WelfareMeterMetric {
                    label: "Sebaran IDM 60 Desa / 9 Kecamatan".into(),
                    value: format!("{} s.d. {}", fmt_dec(m5.idm_2023_summary.lowest_avg, 4), fmt_dec(m5.idm_2023_summary.highest_avg, 4)),
                    period: "2023".into(),
                    source_label: "Bapperida Mempawah (Bank Oneda)".into(),
                    scope_badge: "Desa / Kecamatan".into(),
                    note: "Masih memakai basis IDM 2023 sebelum transisi ke Indeks Desa 6 dimensi.".into(),
                },
                WelfareMeterMetric {
                    label: "PBJT Makan-Minum & Perhotelan".into(),
                    value: format!(
                        "Rp{} M (+{}%)",
                        fmt_dec(pbjt_mamin.value_2025_rp / 1_000_000_000.0, 2),
                        fmt_dec(pbjt_mamin.yoy_pct, 1),
                    ),
                    period: "2025".into(),
                    source_label: "Bapenda Mempawah (Bank Oneda)".into(),
                    scope_badge: "Kabupaten (Bulanan)".into(),
                    note: "Sinyal positif aktivitas makan-minum dan jasa akomodasi lokal.".into(),
                },
                WelfareMeterMetric {
                    label: "Cakupan Spasial Rintisan".into(),
                    value: format!("{} kec · {} desa/kel", m5.wilkerstat_coverage.kecamatan_count, m5.wilkerstat_coverage.desa_kelurahan_count),
                    period: "2026".into(),
                    source_label: "Kerangka Spasial Kab. Mempawah".into(),
                    scope_badge: "Desa / SLS".into(),
                    note: format!("Mencakup {} KK & {} unit usaha non-PII; {}", fmt_int_id(m5.wilkerstat_coverage.kk_total), fmt_int_id(m5.wilkerstat_coverage.usaha_total), m5.usaha_mikro_quality_note),
                },
            ],
            missing_items: vec![
                "Indeks Desa 6 dimensi (Permendesa 9/2024 & 5/2026) tahun 2025–2026 & Podes terbaru".into(),
                "Struktur & omzet UMKM vs usaha besar dari Sensus Ekonomi 2026 serta realisasi KUR OJK".into(),
                "Komposit Indeks Pembangunan Ekonomi Inklusif (IPEI Bappenas) 3 pilar 21 indikator & PBJT 2026+".into(),
            ],
        },
        WelfareMeterCard {
            id: "meter-6".into(),
            code: "Rem Pengaman".into(),
            title: "Daya Dukung Lingkungan & Harga Pangan".into(),
            subtitle: "Guardrail agar pertumbuhan ekonomi tidak memakan kualitas ekologi dan keterjangkauan pangan pokok.".into(),
            status: "alert".into(),
            status_label: "IKLH & Beras Melandai, IPH Kosong".into(),
            takeaway: format!(
                "IKLH 2025 melandai ke {} poin (dari {} pada 2024) dan produksi beras turun {}% menjadi {} ton ({}), sementara pantauan harga harian SP2KP pasar lokal masih kosong.",
                fmt_dec(iklh_v, 2),
                fmt_dec(iklh_prev, 2),
                fmt_dec(beras_drop_pct, 1),
                fmt_int_id(beras_v.round() as i64),
                beras_y,
            ),
            metrics: vec![
                WelfareMeterMetric {
                    label: "Indeks Kualitas Lingkungan Hidup (IKLH)".into(),
                    value: format!("{} poin", fmt_dec(iklh_v, 2)),
                    period: iklh_y,
                    source_label: "SIPD e-Walidata Kab. Mempawah".into(),
                    scope_badge: "Kabupaten".into(),
                    note: "Turun -0,68 poin pada 2025 dibanding 2024 (67,98).".into(),
                },
                WelfareMeterMetric {
                    label: "Produksi Beras KSA".into(),
                    value: format!("{} ton", fmt_int_id(beras_v.round() as i64)),
                    period: beras_y,
                    source_label: "KSA BPS Kab. Mempawah".into(),
                    scope_badge: "Kabupaten".into(),
                    note: "Turun berturut dari 37.308 ton (2024) ke 25.066 ton (2025).".into(),
                },
                WelfareMeterMetric {
                    label: "Inflasi Proksi & NTP Konteks Provinsi".into(),
                    value: format!(
                        "Pontianak {}% · NTP {}",
                        fmt_dec(m6.inflasi_yoy_terakhir.kota_pontianak_yoy_pct, 2),
                        fmt_dec(latest_ntp.map(|p| p.value).unwrap_or(0.0), 2),
                    ),
                    period: m6.inflasi_yoy_terakhir.period.clone(),
                    source_label: "BPS Prov. Kalimantan Barat".into(),
                    scope_badge: "Konteks Provinsi / Proksi".into(),
                    note: format!(
                        "Kalbar YoY {}%. Hanya representatif tingkat provinsi/kota IHK, bukan kabupaten.",
                        fmt_dec(m6.inflasi_yoy_terakhir.kalbar_yoy_pct, 2),
                    ),
                },
            ],
            missing_items: vec![
                "Data harga pangan harian Pasar Sebukit Rama / Indeks Perkembangan Harga (IPH) kabupaten".into(),
            ],
        },
    ];

    let traps = vec![
        WelfareMethodTrap {
            id: "trap-prov-kab".into(),
            title: "Jangan Memaksa Indikator Provinsi Turun ke Kabupaten".into(),
            rule: "IHK resmi hanya terbit untuk kota IHK terpilih, sementara NTP/NTN dan Indeks Kebahagiaan (SPTK) dirancang representatif di level provinsi.".into(),
            example: "Di portal ini, NTP Kalimantan Barat (174,71 pada Nov 2026) dan inflasi Kota Pontianak (3,03% YoY) selalu ditandai sebagai Konteks Provinsi/Proksi, sambil menyiapkan pemulihan IPH harian Mempawah.".to_string(),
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
            example: "Rasio Gini 0,257 (2025) tetap perlu disandingkan dengan tren PBJT konsumsi, share PK-RT terhadap PDRB, dan kepesertaan tenaga kerja formal agar kesenjangan riil tidak terbaca terlalu datar.".to_string(),
        },
    ];

    let roadmap_gaps = vec![
        WelfareRoadmapGap {
            id: "gap-susenas-median".into(),
            meter_label: "Meteran 2 & 4".into(),
            indicator_title: "Median pengeluaran riil, konsumsi 40% terbawah, Rasio Palma, & populasi hampir miskin (1,2–1,5× GK)".into(),
            status_label: "Belum tersedia di hulu — dijadwalkan".into(),
            target_window: "Triwulan I 2027 (Jelang LKPJ & RKPD)".into(),
            source_plan: "Tabulasi Susenas BPS Kab. Mempawah dengan guard RSE <= 25%.".into(),
            action_url: "/peta-jalan".into(),
        },
        WelfareRoadmapGap {
            id: "gap-sakernas-bpjs".into(),
            meter_label: "Meteran 3".into(),
            indicator_title: "Sakernas 2024–2026 (formal/informal, median upah riil, setengah pengangguran) & kepesertaan BPJS Ketenagakerjaan".into(),
            status_label: "Belum tersedia di hulu — dijadwalkan".into(),
            target_window: "Triwulan I 2027".into(),
            source_plan: "BPS Kab. Mempawah & pertukaran agregat non-PII BPJS TK / Disnaker.".into(),
            action_url: "/peta-jalan".into(),
        },
        WelfareRoadmapGap {
            id: "gap-dtsen".into(),
            meter_label: "Meteran 4".into(),
            indicator_title: "Laju naik-kelas desil keluarga (graduation rate Desil 1–3) berbasis DTSEN triwulanan".into(),
            status_label: "Menunggu jalur agregat bebas BNBA".into(),
            target_window: "Triwulan II 2027".into(),
            source_plan: "Agregasi tertutup Enklave Zona 1 (Inpres 4/2025, 0 BNBA keluar).".into(),
            action_url: "/peta-jalan".into(),
        },
        WelfareRoadmapGap {
            id: "gap-indeks-desa".into(),
            meter_label: "Meteran 5".into(),
            indicator_title: "Indeks Desa 6 dimensi (2025–2026) pengganti IDM 2023 & data Podes mutakhir".into(),
            status_label: "Masih baseline IDM 2023 — dijadwalkan".into(),
            target_window: "Triwulan I–II 2027".into(),
            source_plan: "Permendesa 9/2024 & 5/2026 untuk 60 desa & 7 kelurahan.".into(),
            action_url: "/peta-jalan".into(),
        },
        WelfareRoadmapGap {
            id: "gap-se2026-kur".into(),
            meter_label: "Meteran 5".into(),
            indicator_title: "Struktur & omzet UMKM vs usaha besar (SE2026), realisasi KUR OJK, & koreksi skala e-Walidata UMKM".into(),
            status_label: "Menunggu agregat SE2026 & OJK".into(),
            target_window: "Triwulan II–III 2027".into(),
            source_plan: "SE2026 BPS (agregat kecamatan/KBLI non-PII), OJK, & DPMPTSPKUKM.".into(),
            action_url: "/peta-jalan".into(),
        },
        WelfareRoadmapGap {
            id: "gap-pbjt-ipei".into(),
            meter_label: "Meteran 1 & 5".into(),
            indicator_title: "Otomasi PBJT Bapenda 2026+, PDRB Pengeluaran triwulanan 2026+, & skor komposit IPEI Bappenas".into(),
            status_label: "Disiapkan di backend analitik".into(),
            target_window: "Triwulan I 2027".into(),
            source_plan: "Bank Oneda Bapenda & kalkulator 21 indikator IPEI skala 0–10.".into(),
            action_url: "/peta-jalan".into(),
        },
        WelfareRoadmapGap {
            id: "gap-iph-sp2kp".into(),
            meter_label: "Rem Pengaman".into(),
            indicator_title: "Pemulihan data harga pangan harian Pasar Sebukit Rama / IPH kabupaten".into(),
            status_label: "Belum tersambung di PostgreSQL — prioritas TPID".into(),
            target_window: "Triwulan I 2027".into(),
            source_plan: "Ekspor resmi SP2KP / pantauan harga harian Disperindagnaker Mempawah.".into(),
            action_url: "/peta-jalan".into(),
        },
    ];

    Ok(WelfareDashboardReport {
        generated_date: snap.generated_date,
        ref_area_name: snap.ref_area_name,
        provenance_note: snap.provenance_note,
        headline_verdict: WelfareHeadlineVerdict {
            status: "warning".into(),
            status_label: "Alarm Divergensi Enklave".into(),
            title: "PDRB 2025 Melonjak +8,24%, Namun Belanja Warga Hanya +4,84%".into(),
            summary: "Pertumbuhan output didorong lonjakan Industri Pengolahan (+44,05% di 2025 dan +58,19% di Q2 2026) serta gelombang investasi konstruksi (PMTB +78,58% di 2024). Porsi konsumsi rumah tangga dalam ekonomi daerah menyusut dari 58,19% (2022) menjadi 53,73% (2025), menandakan sebagian nilai tambah belum otomatis menetes ke dompet warga.".into(),
            decision_rule: "Aturan baca 5+1: PDRB tinggi + Meteran Dompet Warga & Kualitas Kerja tertinggal = alarm evaluasi vokasi tenaga kerja lokal, kemitraan rantai pasok UMKM, dan pengendalian harga pangan.".to_string(),
        },
        available_count: 14,
        gap_count: roadmap_gaps.len(),
        meters,
        enclave_series,
        village_disparity,
        pbjt_comparison: pbjt_rows,
        traps,
        roadmap_gaps,
    })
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
        assert_eq!(report.village_disparity.len(), 9);
        assert!(!report.roadmap_gaps.is_empty());

        let json = serde_json::to_string(&report).expect("serialize welfare report");
        assert!(!json.contains("PH-012"));
        assert!(!json.contains("bps.6104"));
        assert!(!json.contains("dssd."));
    }
}
