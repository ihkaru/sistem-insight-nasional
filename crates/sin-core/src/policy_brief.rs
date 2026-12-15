use std::path::Path;

use serde::Serialize;

use crate::error::SinResult;
use crate::store::CentralStore;
use crate::welfare::{
    WelfareDashboardReport, load_welfare_dashboard_report, load_welfare_dashboard_report_live,
};

#[derive(Debug, Clone, Serialize)]
pub struct PolicyBriefReport {
    pub generated_date: String,
    pub ref_area_name: String,
    pub executive_bluf: ExecutiveBluf,
    pub decision_roles: Vec<PolicyRoleFilter>,
    pub headline_signals: Vec<HumanSignalCard>,
    pub prescriptions: Vec<PolicyPrescription>,
    pub fiscal_reality_note: String,
    pub plain_glossary: Vec<PlainGlossaryItem>,
    pub slides: Vec<PolicyDeckSlide>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExecutiveBluf {
    pub kicker: String,
    pub headline: String,
    pub summary: String,
    pub core_paradox: String,
    pub framework_note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PolicyRoleFilter {
    pub id: String,
    pub label: String,
    pub focus: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HumanSignalCard {
    pub id: String,
    pub plain_headline: String,
    pub figure: String,
    pub technical_basis: String,
    pub linked_policy_id: String,
    pub source_citation: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EvidenceChartLink {
    pub chart_number: usize,
    pub label: String,
    pub topic: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TheoryOfChangeChain {
    pub action_input: String,
    pub immediate_output: String,
    pub citizen_outcome: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PolicyPrescription {
    pub id: String,
    pub priority_rank: usize,
    pub urgency_label: String,
    pub title: String,
    pub plain_problem: String,
    pub root_cause: String,
    pub lead_opd: String,
    pub partner_opds: Vec<String>,
    pub role_groups: Vec<String>,
    pub fiscal_intensity: String,
    pub quick_wins_90d: Vec<String>,
    pub structural_12m: Vec<String>,
    pub theory_of_change: TheoryOfChangeChain,
    pub success_metric: String,
    pub honesty_guardrail: String,
    pub evidence_charts: Vec<EvidenceChartLink>,
    pub source_citation: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlainGlossaryItem {
    pub term: String,
    pub plain_meaning: String,
    pub mempawah_example: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PolicyDeckSlide {
    pub id: String,
    pub section: String,
    pub kicker: String,
    pub title: String,
    pub big_number: String,
    pub big_number_label: String,
    pub takeaway: String,
    pub bullets: Vec<String>,
    pub owner_line: String,
    pub source_citation: String,
    pub speaker_notes: Vec<String>,
    pub duration_min: u8,
}

struct ExtractedFacts {
    pdrb_25: f64,
    pkrt_25: f64,
    q3_pdrb: f64,
    q3_pkrt: f64,
    q3_share: f64,
    engel_26: f64,
    b40_engel: f64,
    b40_makan_rb: i64,
    b40_total_rb: i64,
    b40_kalori: f64,
    b40_protein: f64,
    kalori_26: f64,
    informal_25: f64,
    formal_25: f64,
    kurang_35_pct: f64,
    umk_26_jt: f64,
    p0_26: f64,
    p1_26: f64,
    beras_26_ton: i64,
    beras_18_ton: i64,
    beras_drop_24_pct: f64,
    iklh_25: f64,
    sadaniang_idm: f64,
    jongkat_idm: f64,
    blankspot_sadaniang: usize,
    jalan_non_aspal: usize,
    tanpa_bank: usize,
    tanpa_pasar: usize,
    sid_stagnan: usize,
    apbdes_belanja_m: f64,
    apbdes_pemberdayaan_m: f64,
    apbdes_pades_jt: f64,
    tinja_perairan_pct: f64,
    kur_25: i64,
    umi_25: i64,
    laku_pandai_25: i64,
}

fn fmt_dec(val: f64, digits: usize) -> String {
    format!("{val:.digits$}").replace('.', ",")
}

fn fmt_int(val: i64) -> String {
    let digits: Vec<char> = val.abs().to_string().chars().collect();
    let mut out = String::new();
    for (idx, ch) in digits.iter().enumerate() {
        if idx > 0 && (digits.len() - idx) % 3 == 0 {
            out.push('.');
        }
        out.push(*ch);
    }
    if val < 0 { format!("-{out}") } else { out }
}

fn extract_facts(r: &WelfareDashboardReport) -> ExtractedFacts {
    let e25 = r.enclave_series.last();
    let q3 = r.quarterly_series.last().or_else(|| r.quarterly_2026.last());
    let engel_26 = r
        .wallet_series
        .iter()
        .rev()
        .find_map(|w| w.engel_share_pct)
        .unwrap_or(59.55);
    let b40 = r
        .distribusi_2026
        .iter()
        .find(|d| d.kelompok.contains("Terbawah"));
    let kalori_26 = r
        .nutrition_series
        .iter()
        .rev()
        .find_map(|n| n.kalori_kkal)
        .unwrap_or(1912.38);
    let sak_last = r.sakernas_trend.last();
    let pov_last = r.poverty_series.last();
    let beras_last = r.guardrail_series.last().map(|g| g.beras_ribu_ton).unwrap_or(22.55);
    let beras_first = r.guardrail_series.first().map(|g| g.beras_ribu_ton).unwrap_or(40.29);
    let beras_24 = r
        .guardrail_series
        .iter()
        .find(|g| g.year == "2024")
        .map(|g| g.beras_ribu_ton)
        .unwrap_or(37.31);
    let iklh_25 = r
        .guardrail_series
        .iter()
        .rev()
        .find_map(|g| g.iklh_poin)
        .unwrap_or(67.30);
    let sadaniang = r
        .village_disparity
        .iter()
        .find(|v| v.kecamatan.eq_ignore_ascii_case("SADANIANG"));
    let jongkat = r
        .village_disparity
        .iter()
        .find(|v| v.kecamatan.eq_ignore_ascii_case("JONGKAT"));
    let umk_26 = r
        .umk_history
        .last()
        .map(|u| u.value / 1_000_000.0)
        .unwrap_or(3.22);

    ExtractedFacts {
        pdrb_25: e25.map(|x| x.pdrb_lpe_pct).unwrap_or(8.24),
        pkrt_25: e25.map(|x| x.pkrt_lpe_pct).unwrap_or(4.84),
        q3_pdrb: q3.map(|x| x.pdrb_yoy_pct).unwrap_or(7.67),
        q3_pkrt: q3.map(|x| x.pkrt_yoy_pct).unwrap_or(4.65),
        q3_share: q3.map(|x| x.pkrt_share_pct).unwrap_or(52.74),
        engel_26,
        b40_engel: b40.map(|x| x.engel_pct).unwrap_or(64.04),
        b40_makan_rb: b40.map(|x| x.makanan_rp / 1000).unwrap_or(526),
        b40_total_rb: b40.map(|x| x.total_rp / 1000).unwrap_or(821),
        b40_kalori: b40.map(|x| x.kalori_kkal).unwrap_or(1618.66),
        b40_protein: b40.map(|x| x.protein_gram).unwrap_or(49.24),
        kalori_26,
        informal_25: sak_last.map(|x| x.informal_pct).unwrap_or(57.39),
        formal_25: sak_last.map(|x| x.formal_pct).unwrap_or(42.61),
        kurang_35_pct: r
            .jam_kerja_2024
            .as_ref()
            .map(|j| j.kurang_35_pct)
            .unwrap_or(37.60),
        umk_26_jt: umk_26,
        p0_26: pov_last.map(|x| x.p0_pct).unwrap_or(4.01),
        p1_26: pov_last.map(|x| x.p1_index).unwrap_or(0.36),
        beras_26_ton: (beras_last * 1000.0).round() as i64,
        beras_18_ton: (beras_first * 1000.0).round() as i64,
        beras_drop_24_pct: if beras_24 > 0.0 {
            ((beras_last - beras_24) / beras_24) * 100.0
        } else {
            -39.6
        },
        iklh_25,
        sadaniang_idm: sadaniang.map(|x| x.avg_idm).unwrap_or(0.6710),
        jongkat_idm: jongkat.map(|x| x.avg_idm).unwrap_or(0.9151),
        blankspot_sadaniang: r
            .podes_2025
            .as_ref()
            .map(|p| p.internet_blankspot_sadaniang_desa)
            .unwrap_or(4),
        jalan_non_aspal: r
            .podes_2025
            .as_ref()
            .map(|p| p.jalan_diperkeras_sadaniang_desa)
            .unwrap_or(3),
        tanpa_bank: r.podes_2025.as_ref().map(|p| p.tanpa_bank_desa).unwrap_or(60),
        tanpa_pasar: r.podes_2025.as_ref().map(|p| p.tanpa_pasar_desa).unwrap_or(45),
        sid_stagnan: r
            .podes_2025
            .as_ref()
            .map(|p| p.sid_tidak_diperbarui_desa + p.sid_tidak_ada_desa)
            .unwrap_or(19),
        apbdes_belanja_m: r
            .apbdes_mempawah
            .as_ref()
            .map(|a| a.belanja_anggaran_2025_rp / 1_000_000_000.0)
            .unwrap_or(146.76),
        apbdes_pemberdayaan_m: r
            .apbdes_mempawah
            .as_ref()
            .map(|a| a.pemberdayaan_2025_rp / 1_000_000_000.0)
            .unwrap_or(18.41),
        apbdes_pades_jt: r
            .apbdes_mempawah
            .as_ref()
            .map(|a| a.pades_2025_rp / 1_000_000.0)
            .unwrap_or(130.6),
        tinja_perairan_pct: r
            .hunian_2026
            .as_ref()
            .map(|h| h.tinja_danau_laut_pct)
            .unwrap_or(3.17),
        kur_25: r.financing_summary.kur_2025_debitur,
        umi_25: r.financing_summary.umi_2025_debitur,
        laku_pandai_25: r
            .laku_pandai_series
            .last()
            .map(|p| p.value as i64)
            .unwrap_or(2853),
    }
}

fn build_prescriptions(f: &ExtractedFacts) -> Vec<PolicyPrescription> {
    vec![
        PolicyPrescription {
            id: "POL-01".into(),
            priority_rank: 1,
            urgency_label: "Prioritas 1 · Mendesak".into(),
            title: "Tahan Lonjakan Belanja Pangan & Kejar Gizi Keluarga 40% Terbawah".into(),
            plain_problem: format!(
                "Di keluarga lapisan 40% terbawah, Rp6,4 dari setiap Rp10 uang belanja habis hanya untuk makan ({}% · Rp{} rb dari Rp{} rb/orang/bulan), tetapi asupan kalorinya baru {} kkal/hari (kurang ~481 kkal dari standar 2.100 kkal) dan protein {} g/hari.",
                fmt_dec(f.b40_engel, 2),
                fmt_int(f.b40_makan_rb),
                fmt_int(f.b40_total_rb),
                fmt_dec(f.b40_kalori, 0),
                fmt_dec(f.b40_protein, 2),
            ),
            root_cause: format!(
                "Porsi belanja pangan kabupaten melonjak ke {}% pada 2026 (tertinggi dalam 8 tahun). Pantauan harian SP2KP Pasar Sebukit Rama (7 Des 2026) mencatat Beras Medium Rp14.500, Beras Premium Rp16.500, Cabai Merah Keriting Rp70.000, & Telur Rp31.000 sudah menembus HET/HAP di tengah turunnya produksi beras lokal.",
                fmt_dec(f.engel_26, 2),
            ),
            lead_opd: "TPID & Disperindagnaker Kab. Mempawah".into(),
            partner_opds: vec![
                "Dinas Pertanian KPKP".into(),
                "Dinas Kesehatan-PPKB".into(),
                "60 Pemerintah Desa".into(),
            ],
            role_groups: vec!["bupati_bapperida".into(), "pangan_tpid".into()],
            fiscal_intensity: "Rendah–Sedang (realokasi belanja pangan & operasi pasar)".into(),
            quick_wins_90d: vec![
                "Gunakan pantauan harian SP2KP Pasar Sebukit Rama yang kini aktif di portal (7 Des 2026: Beras Medium Rp14.500, Premium Rp16.500, Cabai Keriting Rp70.000 melampaui HET/HAP) untuk memicu operasi pasar TPID mingguan tepat waktu, dan perluas pantauan ke pasar kecamatan pedalaman.".into(),
                "Arahkan paket pangan murah dan PMT lokal berbasis ikan/telur produksi petani-nelayan Mempawah ke desa dengan proporsi keluarga rentan tertinggi.".into(),
            ],
            structural_12m: vec![
                "Gunakan payung Permendesa PDT No. 11/2026 (Pasal 5 ayat 1 huruf a & c, Lampiran hal. 17–19) untuk mengarahkan Dana Desa TA 2027 ke lumbung pangan desa, prasarana pemasaran di aset desa, kolam ikan/penetas telur, pekarangan pangan lestari, penyertaan modal unit pangan BUMDesa, serta PMT lokal bergizi.".into(),
                "Gabungkan edukasi gizi protein lokal (ikan/telur) dalam posyandu & program pencegahan stunting tanpa menambah aplikasi pelaporan baru.".into(),
            ],
            theory_of_change: TheoryOfChangeChain {
                action_input: "Pemantauan harga harian TPID + operasi pasar tepat waktu + kontrak pangan lokal desa".into(),
                immediate_output: "Gejolak harga beras & lauk hewani di pasar rakyat mereda lebih cepat".into(),
                citizen_outcome: "Porsi belanja makanan turun ke <57% dan kalori keluarga 40% terbawah mendekati 2.100 kkal/hari".into(),
            },
            success_metric: "Pasar Sebukit Rama terpantau harian, porsi belanja makanan kembali <=56,5%, dan kalori rata-rata naik >2.000 kkal/hari.".into(),
            honesty_guardrail: "Pagar Kejujuran: Pemda tidak mengendalikan harga komoditas global/nasional, tetapi berwenang langsung pada kelancaran distribusi pasar lokal, operasi pasar TPID, dan prioritas pangan desa.".into(),
            evidence_charts: vec![
                EvidenceChartLink { chart_number: 15, label: "Porsi Belanja Pangan 2017–2026".into(), topic: "dompet".into() },
                EvidenceChartLink { chart_number: 16, label: "Distribusi 40%-40%-20% (2026)".into(), topic: "dompet".into() },
                EvidenceChartLink { chart_number: 22, label: "Kalori Harian 2009–2026".into(), topic: "dompet".into() },
            ],
            source_citation: "BPS Kab. Mempawah (Statistik Kesra 2026 Tabel 7.1–7.3, RSE 1,14%–2,84%), SP2KP Kemendag (/trx/harga-harian Pasar Sebukit Rama 7 Des 2026), & Permendesa PDT No. 11/2026".into(),
        },
        PolicyPrescription {
            id: "POL-02".into(),
            priority_rank: 2,
            urgency_label: "Prioritas 2 · Pemerataan Ekonomi".into(),
            title: "Sambungkan Industri Besar ke Kerja Formal & Rantai Pasok UMKM Lokal".into(),
            plain_problem: format!(
                "Ekonomi Mempawah tumbuh kencang (+{}% pada 2025 & +{}% di 2026 Q3), tetapi belanja harian warga tertinggal (+{}% di Q3; porsi menyusut ke {}%). Hampir 6 dari 10 pekerja ({}%) berada di sektor informal tanpa jaminan tetap, dan {}% bekerja di bawah 35 jam/minggu.",
                fmt_dec(f.pdrb_25, 2),
                fmt_dec(f.q3_pdrb, 2),
                fmt_dec(f.q3_pkrt, 2),
                fmt_dec(f.q3_share, 2),
                fmt_dec(f.informal_25, 2),
                fmt_dec(f.kurang_35_pct, 2),
            ),
            root_cause: format!(
                "Lonjakan output Industri Pengolahan (+58,19% di Q2 & +47,74% di Q3 2026) belum otomatis mengalir ke upah dan pesanan 14.478 UMKM lokal; porsi kerja formal justru turun lagi ke {}% (2025) meski UMK 2026 sudah naik ke Rp{} jt.",
                fmt_dec(f.formal_25, 2),
                fmt_dec(f.umk_26_jt, 2),
            ),
            lead_opd: "Disperindagnaker & DPMPTSPKUKM Kab. Mempawah".into(),
            partner_opds: vec![
                "Bapperida".into(),
                "BLK / Sekolah Vokasi".into(),
                "BPJS Ketenagakerjaan & Perbankan Penyalur KUR/UMi".into(),
            ],
            role_groups: vec!["bupati_bapperida".into(), "naker_umkm".into()],
            fiscal_intensity: "Rendah (regulasi kemitraan, kurasi vokasi, & temu bisnis)".into(),
            quick_wins_90d: vec![
                "Gelar temu kemitraan (business matching) terikat kontrak antara kawasan industri/pelabuhan dengan UMKM lokal: katering & makan-minum (3.172 unit), perdagangan & bengkel (6.932 unit), serta logistik/jasa penunjang.".into(),
                "Cocokkan kurikulum pelatihan vokasi daerah dengan daftar posisi teknis riil pabrik & kontraktor lokal agar warga Mempawah terserap di pekerjaan formal.".into(),
            ],
            structural_12m: vec![
                format!(
                    "Pasangkan penyaluran kredit mikro ({} debitur KUR & {} debitur UMi) dengan pendampingan pembukuan, izin usaha (NIB), dan standar pemasok agar UMKM naik kelas masuk rantai pasok industri.",
                    fmt_int(f.kur_25),
                    fmt_int(f.umi_25),
                ),
                "Manfaatkan terobosan Permendesa PDT No. 11/2026 (Pasal 1 angka 17, Pasal 5 ayat 1 huruf d, Pasal 11 ayat 3, Lampiran hal. 20): Dana Desa mulai TA 2027 boleh membiayai bantuan iuran JKK & JKM BPJS Ketenagakerjaan bagi Pekerja Miskin & Tidak Mampu (pekerja mandiri/informal DTSEN Desil I–IV via Musdes + SK Kades) serta Padat Karya Tunai Desa dengan porsi upah 30%–50%.".into(),
            ],
            theory_of_change: TheoryOfChangeChain {
                action_input: "Kemitraan pemasok UMKM-industri + vokasi berbasis lowongan riil + perlindungan BPU".into(),
                immediate_output: "Penyerapan pekerja lokal bersertifikat & transaksi UMKM lokal (tercermin di PBJT & omzet) meningkat".into(),
                citizen_outcome: "Porsi kerja formal kembali >48% dan laju belanja harian warga (PK-RT) menyusul pertumbuhan PDRB".into(),
            },
            success_metric: "Jarak pertumbuhan PDRB vs PK-RT menyempit <1,5 pp dan pekerja formal naik kembali dari 42,61% menuju >=48%.".into(),
            honesty_guardrail: "Pagar Kejujuran: Siklus produksi pabrik besar mengikuti pasar ekspor global; kendali Pemda ada pada daya serap tenaga lokal, porsi kemitraan UMKM, dan jaminan kerja.".into(),
            evidence_charts: vec![
                EvidenceChartLink { chart_number: 1, label: "PDRB vs PK-RT 2011–2025".into(), topic: "enklave".into() },
                EvidenceChartLink { chart_number: 2, label: "Sinyal 15 Triwulan".into(), topic: "enklave".into() },
                EvidenceChartLink { chart_number: 17, label: "Formal vs Informal 2010–2025".into(), topic: "kerja".into() },
                EvidenceChartLink { chart_number: 11, label: "Struktur 14.478 UMKM".into(), topic: "desa_umkm".into() },
            ],
            source_citation: "BPS Mempawah (PDRB 2011–2026 Q3, Sakernas 2010–2025), KemenkopUKM SIDT, DJPb SIKP KUR/UMi, Disnakertrans Kalbar (UMK 2026), & Permendesa PDT No. 11/2026".into(),
        },
        PolicyPrescription {
            id: "POL-03".into(),
            priority_rank: 3,
            urgency_label: "Prioritas 3 · Rem Pengaman".into(),
            title: "Pulihkan Produksi Beras Lokal & Kunci Lahan Pangan + Baku Mutu Lingkungan".into(),
            plain_problem: format!(
                "Produksi beras lokal anjlok {}% hanya dalam 2 tahun terakhir menjadi {} ton (2026) — turun hampir separuh dari {} ton pada 2018 — sementara kualitas lingkungan (IKLH) melandai ke {} poin.",
                fmt_dec(f.beras_drop_24_pct.abs(), 1),
                fmt_int(f.beras_26_ton),
                fmt_int(f.beras_18_ton),
                fmt_dec(f.iklh_25, 2),
            ),
            root_cause: "Kombinasi risiko alih fungsi lahan sawah di koridor industri, gangguan tata air/irigasi, dan tekanan lingkungan berisiko membuat warga Mempawah makin bergantung pada pasokan beras luar daerah.".into(),
            lead_opd: "Dinas Pertanian KPKP & Dinas Lingkungan Hidup (DLH)".into(),
            partner_opds: vec![
                "Dinas PUPR (Irigasi)".into(),
                "Bapperida (Tata Ruang LP2B)".into(),
                "Kelompok Tani Sentra Padi".into(),
            ],
            role_groups: vec!["pangan_tpid".into(), "bupati_bapperida".into()],
            fiscal_intensity: "Sedang (audit lahan cepat + perbaikan irigasi mikro + proteksi RTRW)".into(),
            quick_wins_90d: vec![
                "Lakukan verifikasi lapangan cepat di sentra padi Mempawah untuk memisahkan 3 pemicu utama penurunan 2024–2026: konversi lahan, saluran irigasi rusak, atau kelangkaan benih/pupuk.".into(),
                "Prioritaskan pemeliharaan saluran tersier, irigasi/embung skala desa, jalan usaha tani, lantai jemur gabah, & benih melalui sinergi Distan dan Dana Desa (Permendesa PDT No. 11/2026 Lampiran hal. 18–19).".into(),
            ],
            structural_12m: vec![
                "Kunci batas Lahan Pertanian Pangan Berkelanjutan (LP2B) dalam evaluasi RTRW agar sawah produktif terlindungi dari konversi tak terkendali.".into(),
                "Perketat pemantauan baku mutu air & udara (IKLH) di koridor industri Sungai Kunyit–Jongkat dengan pelaporan terbuka tiap semester.".into(),
            ],
            theory_of_change: TheoryOfChangeChain {
                action_input: "Audit sentra padi + perbaikan irigasi tersier + perlindungan LP2B & pengawasan DLH".into(),
                immediate_output: "Luas tanam & keandalan air sawah pulih serta titik pencemaran terkendali".into(),
                citizen_outcome: "Produksi beras kembali >30.000 ton/tahun, petani terlindungi, dan IKLH naik >68 poin".into(),
            },
            success_metric: "Penurunan produksi beras tertahan & kembali naik menuju >30.000 ton/tahun; IKLH bertahan >=68,0 poin.".into(),
            honesty_guardrail: "Pagar Kejujuran: Panen padi juga dipengaruhi curah hujan/cuaca; target jangka pendek diukur dari luas tanam aktif, fungsi irigasi, dan kepatuhan LP2B.".into(),
            evidence_charts: vec![
                EvidenceChartLink { chart_number: 14, label: "IKLH 2019–2025 & Beras 2018–2026".into(), topic: "lingkungan".into() },
            ],
            source_citation: "BPS KSA Produksi Beras Kab. Mempawah (2018–2026), KLHK/DLH IKLH (2019–2025), & Permendesa PDT No. 11/2026".into(),
        },
        PolicyPrescription {
            id: "POL-04".into(),
            priority_rank: 4,
            urgency_label: "Prioritas 4 · Keadilan Wilayah".into(),
            title: "Tutup Kesenjangan Pedalaman (Sadaniang–Toho): Sinyal, Jalan, & Akses Transaksi".into(),
            plain_problem: format!(
                "Di atas kertas Mempawah #2 se-Kalbar (53/60 Desa Mandiri), tetapi di lapangan Sadaniang tertinggal 0,2441 poin dari Jongkat (IDM {} vs {}): {} dari 6 desa Sadaniang masih tanpa sinyal internet, {} dari 6 desa berjalan non-aspal, dan {} dari 67 desa/kel tanpa bank fisik ({} tanpa pasar).",
                fmt_dec(f.sadaniang_idm, 4),
                fmt_dec(f.jongkat_idm, 4),
                f.blankspot_sadaniang,
                f.jalan_non_aspal,
                f.tanpa_bank,
                f.tanpa_pasar,
            ),
            root_cause: "Pembangunan pesisir-industri melaju jauh lebih cepat daripada konektivitas digital, jalan penghubung kebun, dan fasilitas transaksi di kecamatan pedalaman.".into(),
            lead_opd: "Bapperida, Diskominfo, & Dinas PUPR Kab. Mempawah".into(),
            partner_opds: vec![
                "DPMD".into(),
                "Camat & Kepala Desa Sadaniang dan Toho".into(),
                "OJK / Bank Penyelenggara Agen Laku Pandai".into(),
            ],
            role_groups: vec!["desa_spasial".into(), "bupati_bapperida".into()],
            fiscal_intensity: "Rendah–Sedang (kolaborasi BAKTI/operator + fokus ruas prioritas + agen keuangan)".into(),
            quick_wins_90d: vec![
                format!(
                    "Padukan usulan BAKTI/operator dengan kewenangan eksplisit Permendesa PDT No. 11/2026 (Pasal 5 ayat 2 huruf a & e, Lampiran hal. 20–22) yang membolehkan Dana Desa membiayai tower & jaringan internet warga desa di {} desa blankspot Sadaniang, serta insentif operator data & pemutakhiran SID di {} desa yang stagnan (publikasi via SID kini wajib bersanksi administratif Pasal 13–17).",
                    f.blankspot_sadaniang,
                    f.sid_stagnan,
                ),
                format!(
                    "Petakan perluasan Agen Laku Pandai (kini {} agen) agar menjangkau {} desa/kel yang belum memiliki bank fisik.",
                    fmt_int(f.laku_pandai_25),
                    f.tanpa_bank,
                ),
            ],
            structural_12m: vec![
                "Fokuskan porsi terbatas Belanja Modal, sinergi DAK/provinsi, serta kewenangan rabat beton/pengerasan jalan poros & jembatan Desa (Permendesa PDT No. 11/2026 Lampiran hal. 22) pada 3 ruas penghubung produksi non-aspal di Sadaniang.".into(),
                "Bangun titik kumpul/prasarana pemasaran pangan di aset desa untuk mengurangi ketergantungan pada tengkulak luar di 45 desa tanpa pasar permanen.".into(),
            ],
            theory_of_change: TheoryOfChangeChain {
                action_input: "Penguatan sinyal 4 desa + perluasan Agen Laku Pandai + perbaikan ruas penghubung Sadaniang".into(),
                immediate_output: "Desa blankspot berkurang, transaksi non-tunai tersedia di desa, dan waktu tempuh angkut kebun turun".into(),
                citizen_outcome: "Biaya logistik warga pedalaman lebih murah dan kesenjangan IDM Sadaniang vs pesisir menyempit".into(),
            },
            success_metric: "0 desa blankspot di Sadaniang, 100% SID desa terbarui, dan skor IDM Sadaniang naik melampaui 0,75.".into(),
            honesty_guardrail: "Pagar Kejujuran: Dengan pagu Belanja Modal APBD 2026 menyempit ke 5,12%, perbaikan infrastruktur wajib memanfaatkan kolaborasi BAKTI/provinsi/DAK dan tidak menyebar tipis di banyak proyek kecil.".into(),
            evidence_charts: vec![
                EvidenceChartLink { chart_number: 10, label: "Kesenjangan IDM 9 Kecamatan".into(), topic: "desa_umkm".into() },
                EvidenceChartLink { chart_number: 18, label: "Disparitas Podes 2025".into(), topic: "desa_umkm".into() },
                EvidenceChartLink { chart_number: 13, label: "Pertumbuhan Agen Laku Pandai".into(), topic: "desa_umkm".into() },
            ],
            source_citation: "BPS Mempawah (Podes 2025 Tabel 4.4–6.1), Kemendesa PDTT (IDM 2023 & Indeks Desa 2025), OJK (Laku Pandai 2022–2025), & Permendesa PDT No. 11/2026".into(),
        },
        PolicyPrescription {
            id: "POL-05".into(),
            priority_rank: 5,
            urgency_label: "Prioritas 5 · Kualitas Belanja & Graduasi".into(),
            title: "Tajamkan Belanja Desa (Rp146,8 M) & Kunci Sasaran Keluarga Rentan".into(),
            plain_problem: format!(
                "Penduduk miskin sudah turun ke {}% (P1 membaik ke {}), tetapi APBDesa 60 desa sebesar Rp{} M masih 99,9% bergantung transfer (PADes baru Rp{} jt) dengan porsi Pemberdayaan Masyarakat hanya Rp{} M (12,5%), dan {}% rumah tangga masih membuang tinja ke danau/laut.",
                fmt_dec(f.p0_26, 2),
                fmt_dec(f.p1_26, 2),
                fmt_dec(f.apbdes_belanja_m, 2),
                fmt_dec(f.apbdes_pades_jt, 1),
                fmt_dec(f.apbdes_pemberdayaan_m, 2),
                fmt_dec(f.tinja_perairan_pct, 2),
            ),
            root_cause: "Tanpa panduan fokus RKP Desa berbasis bukti dan jembatan agregat DTSEN yang bersih, belanja desa tersedot rutin penyelenggaraan (Rp63,66 M) dan keluarga hampir miskin rawan jatuh kembali saat harga pangan naik.".into(),
            lead_opd: "DPMD, Bapperida, & Dinas Sosial Kab. Mempawah".into(),
            partner_opds: vec![
                "BPKAD".into(),
                "60 Kepala Desa & Pendamping Desa".into(),
                "BPS Mempawah (Pembinaan Data Desa Cantik)".into(),
            ],
            role_groups: vec!["bupati_bapperida".into(), "desa_spasial".into()],
            fiscal_intensity: "Rendah (realokasi kualitas belanja Rp146,8 M yang sudah berjalan)".into(),
            quick_wins_90d: vec![
                format!(
                    "Terbitkan panduan penyusunan RKP Desa TA 2027 merujuk Permendesa PDT No. 11/2026 (berlaku pasca TA 2026 sesuai Pasal 21): arahkan belanja pemberdayaan (Rp{} M) ke usaha produktif warga rentan, sanitasi aman (tutup sisa {}% buang tinja ke perairan), bantuan material rumah layak huni Rp10–15 jt bagi warga berisiko stunting/TB, dan laporan digital SID <=1 bulan pasca RKP Desa (Pasal 18).",
                    fmt_dec(f.apbdes_pemberdayaan_m, 2),
                    fmt_dec(f.tinja_perairan_pct, 2),
                ),
                "Aktifkan mekanisme agregasi aman (tanpa data pribadi/BNBA keluar) untuk memantau laju naik-kelas keluarga Desil 1–4 DTSEN.".into(),
            ],
            structural_12m: vec![
                "Kembangkan unit usaha BUMDesa yang relevan dengan kebutuhan desa (agen keuangan, gudang gabah/pangan, sewa alat tani) agar PADes bertumbuh dari Rp130,6 jt dan mengurangi ketergantungan penuh pada transfer.".into(),
                "Perluas pendampingan Desa Cantik dari 4 desa ke seluruh 9 kecamatan agar usulan Musrenbang Desa berbasis profil SLS aktual.".into(),
            ],
            theory_of_change: TheoryOfChangeChain {
                action_input: "Fokus RKP Desa ke pemberdayaan & sanitasi + agregat sasaran DTSEN + penguatan BUMDesa".into(),
                immediate_output: "Bantuan & belanja Rp146,8 M desa tepat sasaran ke warga paling rentan dan bebas tumpang tindih".into(),
                citizen_outcome: "Kemiskinan P0 tetap turun <4%, sanitasi layak tuntas 100%, dan kemandirian fiskal desa meningkat".into(),
            },
            success_metric: "Porsi belanja pemberdayaan produktif tepat sasaran meningkat, pembuangan tinja ke perairan turun ke 0%, dan PADes tumbuh tiap tahun.".into(),
            honesty_guardrail: "Pagar Kejujuran: Penurunan Dana Desa membatasi belanja baru; kuncinya adalah menajamkan mutu realokasi APBDesa Rp146,76 M yang sudah ada, bukan menambah proyek birokrasi.".into(),
            evidence_charts: vec![
                EvidenceChartLink { chart_number: 5, label: "Kemiskinan P0 & TPT 2009–2026".into(), topic: "lingkungan".into() },
                EvidenceChartLink { chart_number: 20, label: "Postur APBDesa 2025".into(), topic: "desa_umkm".into() },
                EvidenceChartLink { chart_number: 24, label: "Tren APBDesa 2022–2025".into(), topic: "desa_umkm".into() },
            ],
            source_citation: "BPS Mempawah (Susenas 2009–2026, Kesra 2026), BPS Prov. Kalbar (Keuangan Pemdes 2022–2025), & Permendesa PDT No. 11/2026".into(),
        },
    ]
}

fn build_glossary(f: &ExtractedFacts) -> Vec<PlainGlossaryItem> {
    vec![
        PlainGlossaryItem {
            term: "PK-RT (Konsumsi Rumah Tangga)".into(),
            plain_meaning: "Total uang yang benar-benar dibelanjakan keluarga sehari-hari untuk makan, sekolah, listrik, dan kebutuhan rumah.".into(),
            mempawah_example: format!(
                "Di 2026 Q3, ekonomi tumbuh +{}% tetapi belanja keluarga hanya tumbuh +{}%.",
                fmt_dec(f.q3_pdrb, 2),
                fmt_dec(f.q3_pkrt, 2),
            ),
        },
        PlainGlossaryItem {
            term: "Porsi Belanja Makanan (Porsi Pangan)".into(),
            plain_meaning: "Berapa rupiah dari setiap Rp10 uang belanja warga yang habis hanya untuk membeli makanan (dalam ekonomi dikenal sebagai rasio Engel). Makin tinggi angkanya, makin sempit sisa uang untuk pendidikan, kesehatan, dan tabungan.".into(),
            mempawah_example: format!(
                "Keluarga 40% terbawah menghabiskan Rp6,4 dari setiap Rp10 ({}%) hanya untuk makan.",
                fmt_dec(f.b40_engel, 2),
            ),
        },
        PlainGlossaryItem {
            term: "Pekerja Informal & Jam Kerja <35 Jam".into(),
            plain_meaning: "Pekerja tanpa kontrak tetap/jaminan sosial (berusaha sendiri tanpa karyawan tetap, buruh harian, pekerja keluarga tak dibayar) atau bekerja paruh waktu.".into(),
            mempawah_example: format!(
                "{}% pekerja Mempawah (94.496 orang) ada di sektor informal; {}% bekerja <35 jam/minggu.",
                fmt_dec(f.informal_25, 2),
                fmt_dec(f.kurang_35_pct, 2),
            ),
        },
        PlainGlossaryItem {
            term: "AKG 2.100 kkal (Kecukupan Kalori)".into(),
            plain_meaning: "Standar minimal energi makanan harian per orang agar tubuh sehat dan produktif bekerja atau belajar.".into(),
            mempawah_example: format!(
                "Rata-rata warga masih {} kkal/hari; lapisan 40% terbawah baru {} kkal/hari.",
                fmt_dec(f.kalori_26, 0),
                fmt_dec(f.b40_kalori, 0),
            ),
        },
        PlainGlossaryItem {
            term: "Indeks P1 & Garis Kemiskinan".into(),
            plain_meaning: "Seberapa jauh pengeluaran warga miskin berada di bawah batas layak minimum (Rp522 rb/orang/bulan pada 2026). Makin kecil P1, makin dekat warga miskin untuk keluar dari kemiskinan.".into(),
            mempawah_example: format!(
                "P0 turun ke {}% dan P1 membaik ke {}, tetapi warga hampir miskin tetap rawan saat pangan naik.",
                fmt_dec(f.p0_26, 2),
                fmt_dec(f.p1_26, 2),
            ),
        },
        PlainGlossaryItem {
            term: "TPAK (Tingkat Partisipasi Angkatan Kerja)".into(),
            plain_meaning: "Persentase penduduk usia kerja (15 tahun ke atas) yang aktif bekerja atau sedang mencari kerja. Sisanya berstatus Bukan Angkatan Kerja (sekolah, mengurus rumah tangga, pensiunan, atau berhenti melamar).".into(),
            mempawah_example: "TPAK Mempawah 2026 tercatat 69,03% (melandai dari 73,07% di 2024 dan 71,26% di 2025). Karena itu penurunan TPT (4,30%) wajib dibaca bersama TPAK dan porsi pekerja informal (57,39%).".into(),
        },
        PlainGlossaryItem {
            term: "DTSEN & Siklus Pemutakhiran Triwulanan (Inpres 4/2025)".into(),
            plain_meaning: "Basis data tunggal sosial-ekonomi nasional (menggabungkan Regsosek, DTKS, P3KE, dan Dukcapil) dengan pemeringkatan Desil 1–10. Input desa/Dinsos di SIKS-NG diverifikasi berlapis dan diperingkat ulang secara berkala per triwulan oleh BPS, bukan berubah seketika di hari input.".into(),
            mempawah_example: "DTSEN Desil 1 Mempawah dipakai untuk menyasar keluarga rentan hingga tingkat desa/SLS, sementara angka Kemiskinan BPS (Susenas P0 4,01%) dipakai untuk evaluasi makro RPJMD/RKPD.".into(),
        },
        PlainGlossaryItem {
            term: "RSE (Relative Standard Error)".into(),
            plain_meaning: "Ukuran keandalan hasil survei sampel. Di bawah 25% berarti angka layak dipakai sebagai dasar kebijakan publik.".into(),
            mempawah_example: "Distribusi pengeluaran 40%-40%-20% Susenas 2026 Mempawah memiliki RSE 1,14%–2,84% (sangat andal).".into(),
        },
    ]
}

fn build_slides(f: &ExtractedFacts, policies: &[PolicyPrescription]) -> Vec<PolicyDeckSlide> {
    let mut slides = vec![
        PolicyDeckSlide {
            id: "slide-01-hook".into(),
            section: "Pembuka".into(),
            kicker: "Paparan Keputusan 15 Menit · Kab. Mempawah".into(),
            title: "Ekonomi Tumbuh Kencang, Mengapa Dompet Warga Belum Ikut Lega?".into(),
            big_number: format!("+{}% vs +{}%", fmt_dec(f.pdrb_25, 2), fmt_dec(f.pkrt_25, 2)),
            big_number_label: "Pertumbuhan PDRB 2025 vs Belanja Harian Warga (berlanjut di 2026 Q3: +7,67% vs +4,65%)".into(),
            takeaway: "Tugas kita bukan lagi sekadar mengejar angka pertumbuhan di atas kertas, melainkan menyambungkan pertumbuhan industri agar menetes ke dapur, upah, dan desa warga.".into(),
            bullets: vec![
                format!("Porsi belanja warga dalam ekonomi menyusut ke {}% pada 2026 Q3.", fmt_dec(f.q3_share, 2)),
                format!("Rp6,4 dari setiap Rp10 uang keluarga 40% terbawah habis untuk makan ({}%).", fmt_dec(f.b40_engel, 2)),
                "Paparan ini menyaring 35 seri data & 26 grafik menjadi 5 keputusan kebijakan konkret.".into(),
            ],
            owner_line: "Audiens: Bupati, Bapperida, Kepala OPD, TPID, & Camat/Pemdes".into(),
            source_citation: "BPS Kab. Mempawah — PDRB Pengeluaran 2011–2026 Q3 & Statistik Kesra 2026".into(),
            speaker_notes: vec![
                "Mulai langsung dari paradoks utama tanpa berputar-putar di definisi teknis.".into(),
                "Tegaskan bahwa angka makro (+8,24%) bukan salah, tetapi tidak cukup jika isi dompet warga tertekan pangan.".into(),
                "Sampaikan bahwa rapat ini hanya membahas 5 prioritas aksi nyata, bukan 26 grafik.".into(),
            ],
            duration_min: 2,
        },
        PolicyDeckSlide {
            id: "slide-02-realitas".into(),
            section: "4 Fakta Warga".into(),
            kicker: "Bahasa Warga · Bukan Jargon Statistik".into(),
            title: "Empat Kenyataan di Lapangan yang Perlu Dijawab Kebijakan".into(),
            big_number: "4 Sinyal".into(),
            big_number_label: "Pangan · Kerja Informal · Beras Lokal · Pedalaman Sadaniang".into(),
            takeaway: "Empat indikator ini menjelaskan mengapa warga merasakan biaya hidup berat meski grafik pertumbuhan ekonomi terlihat tinggi.".into(),
            bullets: vec![
                format!("Pangan & Gizi: {}% belanja keluarga bawah untuk makan, tapi kalori baru {} kkal/hr (di bawah 2.100).", fmt_dec(f.b40_engel, 2), fmt_dec(f.b40_kalori, 0)),
                format!("Kualitas Kerja: {}% pekerja di sektor informal & {}% bekerja di bawah 35 jam/minggu.", fmt_dec(f.informal_25, 2), fmt_dec(f.kurang_35_pct, 2)),
                format!("Pangan Lokal: produksi beras turun hampir separuh ({} ton di 2018 -> {} ton di 2026).", fmt_int(f.beras_18_ton), fmt_int(f.beras_26_ton)),
                format!("Keadilan Wilayah: {}/6 desa Sadaniang tanpa sinyal internet & {}/6 jalan non-aspal.", f.blankspot_sadaniang, f.jalan_non_aspal),
            ],
            owner_line: "Kerangka Baca: Minto Pyramid (Kesimpulan dulu) + PDIA (Kewenangan nyata daerah)".into(),
            source_citation: "BPS Mempawah (Susenas 2026, Sakernas 2025, KSA 2018–2026, Podes 2025)".into(),
            speaker_notes: vec![
                "Gunakan bahasa rupiah dan rasio sehari-hari ('Rp6,4 dari Rp10', '6 dari 10 pekerja').".into(),
                "Jika peserta rapat menanyakan grafik detail, arahkan ke halaman /kesejahteraan seusai keputusan disepakati.".into(),
            ],
            duration_min: 2,
        },
    ];

    let big_nums = [
        (format!("{}%", fmt_dec(f.b40_engel, 2)), "Porsi belanja makan keluarga 40% terbawah (kalori 1.619 kkal)"),
        (format!("{}%", fmt_dec(f.informal_25, 2)), "Pekerja informal 2025 (94.496 org) di tengah PDRB +8,24%"),
        (format!("{} ton", fmt_int(f.beras_26_ton)), "Produksi beras 2026 (-39,6% dari 2024; IKLH 67,30)"),
        (format!("{}/6 desa", f.blankspot_sadaniang), "Desa Sadaniang tanpa internet (IDM 0,6710 vs Jongkat 0,9151)"),
        (format!("Rp{} M", fmt_dec(f.apbdes_belanja_m, 2)), "Belanja APBDesa 60 desa (pemberdayaan baru Rp18,41 M)"),
    ];

    for (idx, p) in policies.iter().enumerate() {
        let (bn, bnl) = &big_nums[idx];
        let mut bullets = Vec::new();
        if let Some(q1) = p.quick_wins_90d.first() {
            bullets.push(format!("90 Hari: {q1}"));
        }
        if let Some(s1) = p.structural_12m.first() {
            bullets.push(format!("12 Bulan: {s1}"));
        }
        bullets.push(format!("Target Sukses: {}", p.success_metric));
        slides.push(PolicyDeckSlide {
            id: format!("slide-0{}-{}", idx + 3, p.id.to_lowercase()),
            section: format!("Kebijakan {}", p.priority_rank),
            kicker: format!("{} · {}", p.id, p.urgency_label),
            title: p.title.clone(),
            big_number: bn.clone(),
            big_number_label: (*bnl).to_string(),
            takeaway: p.plain_problem.clone(),
            bullets,
            owner_line: format!("Pengampu Utama: {} · Biaya: {}", p.lead_opd, p.fiscal_intensity),
            source_citation: p.source_citation.clone(),
            speaker_notes: vec![
                format!("Tekankan siapa pemegang tuas utamanya: {}.", p.lead_opd),
                format!("Alur dampak: {} -> {}.", p.theory_of_change.action_input, p.theory_of_change.citizen_outcome),
                p.honesty_guardrail.clone(),
            ],
            duration_min: 2,
        });
    }

    slides.push(PolicyDeckSlide {
        id: "slide-08-fiskal".into(),
        section: "Realitas Fiskal".into(),
        kicker: "Disiplin Anggaran & Pagar Kejujuran".into(),
        title: "Belanja Modal APBD Menyempit: Prioritaskan Realokasi & Regulasi, Bukan Proyek Boros".into(),
        big_number: "5,12%".into(),
        big_number_label: "Pagu Belanja Modal APBD 2026 (turun dari 23,05%) · TKDD tertekan".into(),
        takeaway: "Di ruang fiskal ketat, kebijakan paling efektif adalah kebijakan berbiaya rendah dengan daya ungkit tinggi: data harga harian, kemitraan UMKM-industri, proteksi lahan pangan, dan penajaman Rp146,8 M APBDesa.".into(),
        bullets: vec![
            "Hindari proyek fisik tersebar tipis yang tidak menyelesaikan bottleneck warga.".into(),
            "Manfaatkan payung baru Permendesa PDT No. 11/2026 (13 Nov 2026) untuk pembiayaan Dana Desa TA 2027 (iuran JKK/JKM pekerja informal Desil 1–4, internet desa, SID, & lumbung pangan) + BAKTI/CSR/KUR.".into(),
            "Pagar Kejujuran: pisahkan hasil langsung aksi OPD dari angka makro yang dipengaruhi faktor nasional/cuaca.".into(),
        ],
        owner_line: "Pengawal Fiskal: Bupati, Bapperida, BPKAD, & DPRD (RKPD / APBD)".into(),
        source_citation: "DJPK SIKD Kemenkeu (APBD Mempawah 2020–2026) & Kontrak Pengukuran Dampak Portal".into(),
        speaker_notes: vec![
            "Akui sejak awal bahwa APBD sedang ketat — ini justru membuat rekomendasi kita kredibel di mata BPKAD & Bupati.".into(),
            "Tunjukkan bahwa 4 dari 5 resep prioritas berbiaya rendah-sedang karena berbasis regulasi, kemitraan, dan realokasi.".into(),
        ],
        duration_min: 1,
    });

    slides.push(PolicyDeckSlide {
        id: "slide-09-keputusan".into(),
        section: "Keputusan Rapat".into(),
        kicker: "Komitmen 90 Hari Pertama".into(),
        title: "Tiga Keputusan yang Bisa Diketok Minggu Ini".into(),
        big_number: "90 Hari".into(),
        big_number_label: "Siklus Aksi-Uji-Sesuaikan (PDIA) sebelum evaluasi triwulan berikutnya".into(),
        takeaway: "Jangan menunggu semua 6 celah data terisi sempurna. Mulai dari tiga tuas yang sudah 100% ada di tangan Pemda hari ini.".into(),
        bullets: vec![
            "1. Pakai sinyal harian SP2KP Pasar Sebukit Rama (Beras Med Rp14.500 & Cabai Rp70.000 per 7 Des 2026) untuk operasi pasar TPID mingguan (Disperindagnaker).".into(),
            "2. Jadwalkan temu kemitraan kontrak UMKM-industri + verifikasi sentra padi (DPMPTSPKUKM & Distan KPKP).".into(),
            "3. Kunci surat usulan 4 desa blankspot Sadaniang & panduan fokus RKP Desa Rp146,8 M (Diskominfo & DPMD).".into(),
        ],
        owner_line: "Tindak Lanjut: Evaluasi progres 90 hari di Dashboard Kesejahteraan (/kesejahteraan) & Peta Jalan (/peta-jalan)".into(),
        source_citation: "Sintesis 36 Data Resmi Aktif & 26 Grafik Dashboard 5+1 Kab. Mempawah".into(),
        speaker_notes: vec![
            "Tutup paparan dengan meminta konfirmasi 1 penanggung jawab untuk tiap poin dari 3 keputusan minggu ini.".into(),
            "Tekankan prinsip PDIA: coba cepat 90 hari, ukur hasilnya, lalu perbaiki pada siklus berikutnya.".into(),
        ],
        duration_min: 1,
    });

    slides
}

pub fn load_policy_brief_report(repo_root: &Path) -> SinResult<PolicyBriefReport> {
    let w = load_welfare_dashboard_report(repo_root)?;
    Ok(build_policy_brief_from_welfare(&w))
}

/// PostgreSQL-First live Policy Brief loader (`INV-PG-FIRST`): builds prescriptions & 9-slide deck
/// from live PostgreSQL-backed welfare metrics (gracefully falling back when offline).
pub async fn load_policy_brief_report_live(
    repo_root: &Path,
    store: Option<&CentralStore>,
) -> SinResult<PolicyBriefReport> {
    let w = load_welfare_dashboard_report_live(repo_root, store).await?;
    Ok(build_policy_brief_from_welfare(&w))
}

fn build_policy_brief_from_welfare(w: &WelfareDashboardReport) -> PolicyBriefReport {
    let f = extract_facts(w);
    let prescriptions = build_prescriptions(&f);
    let slides = build_slides(&f, &prescriptions);
    let plain_glossary = build_glossary(&f);

    let headline_signals = vec![
        HumanSignalCard {
            id: "sig-pangan".into(),
            plain_headline: "Rp6,4 dari setiap Rp10 uang keluarga lapisan bawah habis hanya untuk makan".into(),
            figure: format!("{}% Pangan 40% Terbawah · {} kkal", fmt_dec(f.b40_engel, 1), fmt_dec(f.b40_kalori, 0)),
            technical_basis: format!("Porsi makanan rata-rata melonjak ke {}%; kalori B40 kurang ~481 kkal dari AKG 2.100.", fmt_dec(f.engel_26, 2)),
            linked_policy_id: "POL-01".into(),
            source_citation: "BPS Mempawah — Statistik Kesra 2026 Tabel 7.1–7.2 (RSE 1,67%)".into(),
        },
        HumanSignalCard {
            id: "sig-kerja".into(),
            plain_headline: "Hampir 6 dari 10 pekerja belum punya pekerjaan formal berjaminan tetap".into(),
            figure: format!("{}% Informal · {}% <35 jam", fmt_dec(f.informal_25, 1), fmt_dec(f.kurang_35_pct, 1)),
            technical_basis: format!("Saat PDRB tumbuh +{}% (2025), belanja harian warga hanya +{}% dan porsi formal turun ke {}%.", fmt_dec(f.pdrb_25, 2), fmt_dec(f.pkrt_25, 2), fmt_dec(f.formal_25, 2)),
            linked_policy_id: "POL-02".into(),
            source_citation: "BPS Mempawah & Kalbar — PDRB 2025 & Sakernas Ags 2025 Tabel 3.18.1".into(),
        },
        HumanSignalCard {
            id: "sig-beras".into(),
            plain_headline: "Produksi beras lokal turun hampir separuh dalam 8 tahun terakhir".into(),
            figure: format!("{} ton (-{}%)", fmt_int(f.beras_26_ton), fmt_dec(f.beras_drop_24_pct.abs(), 1)),
            technical_basis: format!("Turun dari {} ton (2018) & 37.308 ton (2024) ke {} ton (2026); IKLH melandai ke {}.", fmt_int(f.beras_18_ton), fmt_int(f.beras_26_ton), fmt_dec(f.iklh_25, 2)),
            linked_policy_id: "POL-03".into(),
            source_citation: "BPS KSA Produksi Beras Mempawah (2018–2026) & KLHK/DLH IKLH".into(),
        },
        HumanSignalCard {
            id: "sig-pedalaman".into(),
            plain_headline: "Warga pedalaman Sadaniang masih terhambat sinyal, jalan, dan akses bank/pasar".into(),
            figure: format!("{}/6 Blankspot · {}/67 Tanpa Bank", f.blankspot_sadaniang, f.tanpa_bank),
            technical_basis: format!("Skor IDM Sadaniang ({}) tertinggal 0,2441 poin dari Jongkat ({}); 45/67 desa tanpa pasar.", fmt_dec(f.sadaniang_idm, 4), fmt_dec(f.jongkat_idm, 4)),
            linked_policy_id: "POL-04".into(),
            source_citation: "BPS Mempawah (Podes 2025) & Kemendesa PDTT (IDM 2023)".into(),
        },
    ];

    let decision_roles = vec![
        PolicyRoleFilter {
            id: "semua".into(),
            label: "Semua 5 Prioritas".into(),
            focus: "Pandangan utuh untuk rapat koordinasi pimpinan daerah".into(),
        },
        PolicyRoleFilter {
            id: "bupati_bapperida".into(),
            label: "Bupati & Bapperida".into(),
            focus: "Arah RKPD, realokasi belanja, & pengawalan pemerataan ekonomi".into(),
        },
        PolicyRoleFilter {
            id: "pangan_tpid".into(),
            label: "TPID, Pertanian, & Kesehatan".into(),
            focus: "Stabilitas harga pangan, gizi B40, produksi beras, & lingkungan".into(),
        },
        PolicyRoleFilter {
            id: "naker_umkm".into(),
            label: "Naker, UMKM, & Industri".into(),
            focus: "Penyerapan kerja formal, vokasi, kemitraan rantai pasok, & KUR/UMi".into(),
        },
        PolicyRoleFilter {
            id: "desa_spasial".into(),
            label: "DPMD, Kominfo, PUPR, & Desa".into(),
            focus: "Kejar ketertinggalan Sadaniang, sinyal/jalan, & fokus APBDesa Rp146,8 M".into(),
        },
    ];

    PolicyBriefReport {
        generated_date: w.generated_date.clone(),
        ref_area_name: w.ref_area_name.clone(),
        executive_bluf: ExecutiveBluf {
            kicker: "Ringkasan Keputusan Kebijakan · Bebas Jargon Statistik".into(),
            headline: "5 Langkah Konkret Agar Pertumbuhan Ekonomi Benar-Benar Terasa di Dompet Warga".into(),
            summary: format!(
                "Ekonomi Mempawah melaju +{}% (2025) dan +{}% (2026 Q3), tetapi kesejahteraan warga tertahan oleh 4 sumbatan nyata: beban belanja makan keluarga bawah ({}%), naiknya pekerja informal ({}%), anjloknya produksi beras lokal (-{}%), dan ketertinggalan akses pedalaman (Sadaniang). Halaman ini menerjemahkan 26 grafik teknis menjadi 5 paket aksi yang langsung bisa dieksekusi OPD.",
                fmt_dec(f.pdrb_25, 2),
                fmt_dec(f.q3_pdrb, 2),
                fmt_dec(f.b40_engel, 2),
                fmt_dec(f.informal_25, 2),
                fmt_dec(f.beras_drop_24_pct.abs(), 1),
            ),
            core_paradox: "Prinsip Kerja: Jangan mulai dari 26 grafik. Pilih peran kewenangan Anda di bawah, eksekusi 1–2 langkah 90 hari, lalu buka grafik bukti hanya saat perlu memverifikasi angkanya.".into(),
            framework_note: "Disusun dengan Piramida Minto (kesimpulan dulu), PDIA (aksi cepat sesuai kewenangan daerah), Theory of Change (jalur dampak), dan Pagar Kejujuran agar tidak mengklaim hal di luar kendali Pemda.".into(),
        },
        decision_roles,
        headline_signals,
        prescriptions,
        fiscal_reality_note: "Realitas Anggaran APBD 2026 & Payung Baru Dana Desa TA 2027: Pagu Belanja Modal APBD kabupaten menyempit tajam (23,05% -> 5,12%) dan transfer pusat tertekan. Hadirnya Permendesa PDT No. 11 Tahun 2026 (ditetapkan 13 Nov 2026, mencabut Permendesa PDTT 7/2023) memberi tuas hukum baru bagi 60 desa untuk menanggung iuran JKK/JKM pekerja informal Desil 1–4 DTSEN, tower/jaringan internet desa, insentif operator SID, lumbung pangan, serta sanitasi & rumah layak huni Rp10–15 jt melalui penajaman APBDesa Rp146,76 M — sehingga intervensi tidak membebani APBD kabupaten.".into(),
        plain_glossary,
        slides,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn policy_brief_distills_5_prescriptions_and_15_min_deck_cleanly() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..");
        let brief = load_policy_brief_report(&root).expect("policy brief loads from welfare SSoT");
        assert_eq!(brief.headline_signals.len(), 4);
        assert_eq!(brief.prescriptions.len(), 5);
        assert_eq!(brief.slides.len(), 9);
        assert!(brief.plain_glossary.len() >= 6);

        let total_minutes: u8 = brief.slides.iter().map(|s| s.duration_min).sum();
        assert!(
            total_minutes <= 16,
            "executive deck should stay <= 16 minutes, got {total_minutes}"
        );

        for p in &brief.prescriptions {
            assert!(!p.source_citation.trim().is_empty());
            assert!(!p.quick_wins_90d.is_empty());
            assert!(!p.structural_12m.is_empty());
            assert!(!p.evidence_charts.is_empty());
            assert!(!p.honesty_guardrail.trim().is_empty());
            assert!(!p.lead_opd.trim().is_empty());
        }
        for s in &brief.slides {
            assert!(!s.source_citation.trim().is_empty());
            assert!(!s.speaker_notes.is_empty());
        }

        let json = serde_json::to_string(&brief).expect("serialize policy brief");
        assert!(!json.contains("bps.6104"));
        assert!(!json.contains("dssd."));
        assert!(!json.contains("PH-012"));

        // Anti-jargon check on user-facing headlines, signals, prescriptions, roles, and slides
        let mut display_texts: Vec<&str> = vec![
            &brief.executive_bluf.kicker,
            &brief.executive_bluf.headline,
            &brief.executive_bluf.summary,
            &brief.fiscal_reality_note,
        ];
        for sig in &brief.headline_signals {
            display_texts.extend([
                sig.plain_headline.as_str(),
                sig.figure.as_str(),
                sig.technical_basis.as_str(),
            ]);
        }
        for r in &brief.decision_roles {
            display_texts.extend([r.label.as_str(), r.focus.as_str()]);
        }
        for p in &brief.prescriptions {
            display_texts.extend([
                p.urgency_label.as_str(),
                p.title.as_str(),
                p.plain_problem.as_str(),
                p.success_metric.as_str(),
            ]);
        }
        for s in &brief.slides {
            display_texts.extend([
                s.title.as_str(),
                s.takeaway.as_str(),
                s.source_citation.as_str(),
            ]);
        }
        let joined = display_texts.join("\n").to_lowercase();
        for banned in ["enklave", "divergensi", "engel's share", "engel b40", "seri hulu", "lokus"] {
            assert!(
                !joined.contains(banned),
                "policy brief display copy must not contain rare jargon '{banned}'"
            );
        }
    }
}
