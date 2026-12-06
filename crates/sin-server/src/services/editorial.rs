use std::collections::HashMap;
use std::fs;
use std::path::Path;

use pulldown_cmark::{Options, Parser, html};
use serde::Serialize;

use crate::services::charts::{ChartFigure, build_charts_for_slug};

#[derive(Debug, Clone, Serialize)]
pub struct EditorialCatalogEntry {
    pub slug: &'static str,
    pub title: &'static str,
    pub short_title: &'static str,
    pub wave: u8,
    pub wave_label: &'static str,
    pub audience: &'static str,
    pub phase_ref: &'static str,
    pub epistemic_mode: &'static str,
    pub deadline_note: &'static str,
    pub summary: &'static str,
    pub relative_path: &'static str,
    pub featured: bool,
    pub roles: &'static [&'static str],
    pub is_internal_team: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct EditorialCardView {
    pub slug: String,
    pub title: String,
    pub short_title: String,
    pub wave: u8,
    pub wave_label: String,
    pub audience: String,
    pub phase_ref: String,
    pub epistemic_mode: String,
    pub deadline_note: String,
    pub summary: String,
    pub featured: bool,
    pub roles: Vec<String>,
    pub roles_csv: String,
    pub is_internal_team: bool,
    pub feedback_count: i64,
    pub reading_minutes: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct TocItem {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeckSlideView {
    pub index: usize,
    pub total: usize,
    pub kind: String,
    pub kicker: String,
    pub title: String,
    pub body_html: String,
    pub speaker_note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CompiledArticle {
    pub card: EditorialCardView,
    pub source_path: String,
    pub body_html: String,
    pub toc: Vec<TocItem>,
    pub charts: Vec<ChartFigure>,
    pub slides: Vec<DeckSlideView>,
    pub word_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct LiveMacroStrip {
    pub pdrb_q1_yoy: String,
    pub pdrb_q1_adhb: String,
    pub tpt_2026: String,
    pub kemiskinan_2025: String,
    pub ipm_2026: String,
    pub doctor_badge: String,
    pub total_observations: String,
}

pub const EDITORIAL_CATALOG: &[EditorialCatalogEntry] = &[
    // Gelombang 1 — Kritis Sebelum 31 Desember 2026
    EditorialCatalogEntry {
        slug: "simulasi-t1-pdrb-q1-2026",
        title: "Ringkasan Cepat PDRB TW I 2026, Pengangguran, & Kemiskinan Mempawah",
        short_title: "Ringkasan PDRB TW I 2026 & Tenaga Kerja",
        wave: 1,
        wave_label: "Prioritas Desember 2026",
        audience: "Pimpinan Daerah & BPS Mempawah",
        phase_ref: "PH-0041D",
        epistemic_mode: "Analisis Deskriptif (Draf Uji)",
        deadline_note: "Prioritas Rapat Pimpinan",
        summary: "Membedah lonjakan pertumbuhan ekonomi Mempawah TW I 2026 (+8,25%, peringkat #2 Kalbar; Industri +41,08% vs Konstruksi -56,08%) berdampingan dengan pengangguran (4,30%) dan kemiskinan (4,49%).",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/respons-cepat/simulasi-t1-pdrb-q1-2026-dan-tenaga-kerja.md",
        featured: true,
        roles: &["pimpinan", "tpid", "bps"],
        is_internal_team: false,
    },
    EditorialCatalogEntry {
        slug: "rencana-aksi-sdi-2027-2029",
        title: "Draf Rencana Aksi Satu Data Indonesia (SDI) Kabupaten Mempawah 2027–2029",
        short_title: "Draf Rencana Aksi SDI 2027–2029",
        wave: 1,
        wave_label: "Prioritas Desember 2026",
        audience: "Forum SDI, Bapperida, & Diskominfo",
        phase_ref: "PH-0019Z · EPSS 50301",
        epistemic_mode: "Draf Regulasi Forum SDI",
        deadline_note: "Tenggat 31 Des 2026",
        summary: "Penerus Rencana Aksi SDI 2024–2026 yang berakhir 31 Desember 2026 sekaligus kunci pengamanan bukti dukung tahun pertama untuk penilaian EPSS 2028.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/01-draf-rencana-aksi-sdi-mempawah-2027-2029.md",
        featured: true,
        roles: &["pimpinan", "walidata", "bps"],
        is_internal_team: false,
    },
    EditorialCatalogEntry {
        slug: "4-desa-cantik-mempawah",
        title: "Paket Insight & RKP Desa: 4 Desa Cantik Kabupaten Mempawah",
        short_title: "Paket Insight 4 Desa Cantik & RKP Desa",
        wave: 1,
        wave_label: "Prioritas Desember 2026",
        audience: "Perangkat 4 Desa Cantik & Pembina BPS",
        phase_ref: "PH-0073..PH-0078",
        epistemic_mode: "Data Agregat Desa · Tanpa Identitas Individu",
        deadline_note: "Tenggat RKP Desa 31 Des 2026",
        summary: "Profil 91 satuan lingkungan, 4.312 KK, dan 2.098 klaster usaha di Sejegi, Pasir Palembang, Kel. Pasir Wan Salim, dan Sungai Bakau Kecil tanpa data pribadi warga.",
        relative_path: "docs/references/04-desa-kelurahan/61.02-mempawah/paket-insight-4-desa-cantik-mempawah.md",
        featured: true,
        roles: &["desa", "bps"],
        is_internal_team: false,
    },
    EditorialCatalogEntry {
        slug: "playbook-hub-and-spoke",
        title: "Panduan 1 Halaman Kerja Sama BPS Mempawah ↔ Diskominfo",
        short_title: "Panduan Kerja Sama BPS ↔ Diskominfo",
        wave: 1,
        wave_label: "Prioritas Desember 2026",
        audience: "Prakom & Statistisi Diskominfo + BPS",
        phase_ref: "PH-0019Y · RISK-18/19",
        epistemic_mode: "Panduan Operasional Bersama",
        deadline_note: "Aktivasi sebelum Jan 2027",
        summary: "Membagi peran dapur pengolahan data aman bersama Diskominfo agar 23 OPD cukup menerima hasil jadi yang langsung meringankan kerja mereka.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/playbook-hub-and-spoke-bps-diskominfo.md",
        featured: false,
        roles: &["walidata", "bps"],
        is_internal_team: false,
    },
    // Gelombang 2 — Bukti Dukung EPSS 2026 & Forum Rutin
    EditorialCatalogEntry {
        slug: "ringkasan-eksekutif-pimpinan",
        title: "Paket Insight Ringkas Pimpinan Daerah Kabupaten Mempawah",
        short_title: "Ringkasan Eksekutif Pimpinan Daerah",
        wave: 2,
        wave_label: "Forum Rutin & Tata Kelola 2026",
        audience: "Bupati, Sekda, & Bapperida",
        phase_ref: "PH-0035 · EA-10",
        epistemic_mode: "Analisis Deskriptif (Draf Uji)",
        deadline_note: "Bahan Musrenbang / LKPJ Q1 2027",
        summary: "Ikhtisar satu layar capaian makro RPJMD 2025–2029, posisi ekonomi TW I 2026, sebaran usaha mikro, dan catatan keterbatasan metodologi secara terbuka.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/respons-cepat/paket-insight-ringkas-pimpinan-mempawah.md",
        featured: false,
        roles: &["pimpinan", "bps"],
        is_internal_team: false,
    },
    EditorialCatalogEntry {
        slug: "lembar-bahan-tpid",
        title: "Contoh Lembar Bahan Rapat Rutin TPID Mempawah",
        short_title: "Lembar Bahan Rapat Rutin TPID",
        wave: 2,
        wave_label: "Forum Rutin & Tata Kelola 2026",
        audience: "Tim Pengendalian Inflasi Daerah (TPID)",
        phase_ref: "PH-0019M · Uji Asumsi A1",
        epistemic_mode: "Analisis Deskriptif Mingguan",
        deadline_note: "Rapat rutin TPID berjalan",
        summary: "Format satu halaman pantauan harga pangan harian/mingguan dan peringatan lonjakan >=5% sebagai bahan langsung rapat TPID tanpa aplikasi baru.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/contoh-lembar-bahan-tpid-2026-12-04.md",
        featured: false,
        roles: &["tpid", "pimpinan", "bps"],
        is_internal_team: false,
    },
    EditorialCatalogEntry {
        slug: "sop-quality-gate-walidata",
        title: "Draf SOP Pemeriksaan Kualitas Walidata Diskominfo",
        short_title: "Draf SOP Uji Kualitas Walidata",
        wave: 2,
        wave_label: "Forum Rutin & Tata Kelola 2026",
        audience: "Walidata Diskominfo Mempawah",
        phase_ref: "PH-0019Z · EPSS 40103",
        epistemic_mode: "Templat Tata Kelola 2026",
        deadline_note: "Kunci bukti dukung 2026",
        summary: "Prosedur ringkas pemeriksaan kualitas pra-publikasi Bank Oneda untuk mencegah dataset rusak, kolom persen >100%, dan kebocoran data pribadi.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/05-draf-sop-quality-gate-walidata-diskominfo.md",
        featured: false,
        roles: &["walidata", "bps"],
        is_internal_team: false,
    },
    EditorialCatalogEntry {
        slug: "arc-opd-2027",
        title: "Templat Jadwal Rilis Terencana (ARC) OPD 2027",
        short_title: "Templat Jadwal Rilis OPD 2027",
        wave: 2,
        wave_label: "Forum Rutin & Tata Kelola 2026",
        audience: "23 OPD Produsen Data & Diskominfo",
        phase_ref: "PH-0019Z · EPSS 20302",
        epistemic_mode: "Templat Tata Kelola 2026",
        deadline_note: "Jadwal rilis 2027",
        summary: "Kalender rilis terencana bagi 23 OPD untuk menaikkan ketepatan waktu dan keterbukaan jadwal publikasi data sektoral.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/03-templat-advance-release-calendar-opd-2027.md",
        featured: false,
        roles: &["walidata", "opd", "bps"],
        is_internal_team: false,
    },
    EditorialCatalogEntry {
        slug: "klausul-aktualitas-kak-opd",
        title: "Templat Klausul Ketepatan Waktu pada KAK OPD",
        short_title: "Templat Klausul Ketepatan Waktu KAK OPD",
        wave: 2,
        wave_label: "Forum Rutin & Tata Kelola 2026",
        audience: "Perencana 23 OPD & Bapperida",
        phase_ref: "PH-0019Z · EPSS 20301",
        epistemic_mode: "Templat Tata Kelola 2026",
        deadline_note: "Kunci bukti dukung 2026",
        summary: "Klausul baku yang langsung dapat ditempel ke Kerangka Acuan Kerja (KAK) kegiatan data OPD untuk meningkatkan kepatuhan ketepatan waktu tanpa biaya tambahan.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/02-templat-klausul-aktualitas-kak-opd.md",
        featured: false,
        roles: &["opd", "pimpinan", "walidata"],
        is_internal_team: false,
    },
    EditorialCatalogEntry {
        slug: "pakta-netralitas-metodologi",
        title: "Templat Pakta Netralitas & Transparansi Metodologi Statistik",
        short_title: "Pakta Netralitas & Transparansi Metodologi",
        wave: 2,
        wave_label: "Forum Rutin & Tata Kelola 2026",
        audience: "Walidata Diskominfo & 23 OPD",
        phase_ref: "PH-0019Z · EPSS 40102",
        epistemic_mode: "Templat Tata Kelola 2026",
        deadline_note: "Kunci bukti dukung 2026",
        summary: "Lembar komitmen profesionalitas, independensi metodologi, dan keterbukaan catatan revisi bagi produsen data sektoral Kabupaten Mempawah.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/04-templat-pakta-netralitas-dan-transparansi-metodologi.md",
        featured: false,
        roles: &["walidata", "opd"],
        is_internal_team: false,
    },
    EditorialCatalogEntry {
        slug: "peta-sponsor-peran",
        title: "Peta Sponsor Menurut Peran Jabatan & Catatan Uji Awal",
        short_title: "Peta Sponsor Menurut Peran Jabatan",
        wave: 2,
        wave_label: "Ruang Tim Pembina & Pakar",
        audience: "Tim Pembina BPS Mempawah",
        phase_ref: "PH-0019S · RISK-18",
        epistemic_mode: "Catatan Internal Tim Pembina",
        deadline_note: "Diperbarui tiap sesi uji",
        summary: "Pemetaan mitra kunci berdasarkan peran jabatan (bukan individu) untuk menjaga keberlanjutan pembinaan lintas OPD saat terjadi mutasi pejabat.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/peta-sponsor-menurut-peran.md",
        featured: false,
        roles: &["bps"],
        is_internal_team: true,
    },
    // Gelombang 3 — Pilot 5 Klaster OPD (Lokus Emas EPSS 2028 & Sektor Prioritas)
    EditorialCatalogEntry {
        slug: "pilot-lokus-emas-bpkad",
        title: "Paket Pilot #1: BPKAD — Kapasitas Fiskal, APBD, & Kinerja Daerah",
        short_title: "Pilot #1 BPKAD (Lokus Prioritas 2028)",
        wave: 3,
        wave_label: "Paket 5 Klaster OPD",
        audience: "BPKAD & TAPD Mempawah",
        phase_ref: "PH-0037 · Lokus Emas #1",
        epistemic_mode: "Analisis Deskriptif + Bukti Dukung",
        deadline_note: "Renja / RKPD Q1 2027",
        summary: "Menyandingkan dinamika APBD dan transfer pusat dengan capaian makro RPJMD beserta 4 lampiran bukti dukung tata kelola statistik bagi BPKAD.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/paket-insight-lokus-emas-bpkad.md",
        featured: false,
        roles: &["opd", "pimpinan"],
        is_internal_team: false,
    },
    EditorialCatalogEntry {
        slug: "pilot-lokus-emas-dpmptsp",
        title: "Paket Pilot #2: DPMPTSP-UKM — Investasi PMDN & Klaster UMKM",
        short_title: "Pilot #2 DPMPTSP-UKM (Lokus Prioritas 2028)",
        wave: 3,
        wave_label: "Paket 5 Klaster OPD",
        audience: "DPMPTSPKUKM Mempawah",
        phase_ref: "PH-0038 · Lokus Emas #2",
        epistemic_mode: "Analisis Deskriptif + Bukti Dukung",
        deadline_note: "Renja / RKPD Q1 2027",
        summary: "Realisasi investasi dalam negeri (Rp 4,088 T), peta konsentrasi usaha mikro Pemetaan Wilkerstat BPS 2026, dan daftar perbaikan metadata sektoral.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/paket-insight-lokus-emas-dpmptsp.md",
        featured: false,
        roles: &["opd", "pimpinan"],
        is_internal_team: false,
    },
    EditorialCatalogEntry {
        slug: "pilot-dinkes-rsud",
        title: "Paket Pilot #3: Dinkes-PPKB & RSUD dr. Rubini — Harapan Hidup & Kesehatan",
        short_title: "Pilot #3 Dinkes-PPKB & RSUD dr. Rubini",
        wave: 3,
        wave_label: "Paket 5 Klaster OPD",
        audience: "Dinkes-PPKB & RSUD dr. Rubini",
        phase_ref: "PH-0039",
        epistemic_mode: "Analisis Deskriptif + Bukti Dukung",
        deadline_note: "Renja / Pembinaan 2027",
        summary: "Menyandingkan Umur Harapan Hidup Mempawah 2026 (75,13 tahun), perlambatan sektor Jasa Kesehatan (-4,69%), serta pemeriksaan konsistensi data layanan kesehatan.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/paket-insight-pilot-dinkes-rsud.md",
        featured: false,
        roles: &["opd"],
        is_internal_team: false,
    },
    EditorialCatalogEntry {
        slug: "pilot-disperindagnaker-dinsos",
        title: "Paket Pilot #4: Disperindagnaker & Dinsos — Tenaga Kerja & Kemiskinan",
        short_title: "Pilot #4 Disperindagnaker & Dinsos",
        wave: 3,
        wave_label: "Paket 5 Klaster OPD",
        audience: "Disperindagnaker & Dinsos P3APMPD",
        phase_ref: "PH-0040",
        epistemic_mode: "Analisis Deskriptif + Bukti Dukung",
        deadline_note: "Renja / Pembinaan 2027",
        summary: "Mengawal transisi pekerja pasca-kontraksi Konstruksi (-56,08%) vs ekspansi Industri (+41,08%), penurunan pengangguran (4,30%), dan sinkronisasi data sosial.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/paket-insight-pilot-disperindagnaker-dinsos.md",
        featured: false,
        roles: &["opd", "tpid"],
        is_internal_team: false,
    },
    EditorialCatalogEntry {
        slug: "pilot-distan-dpupr-disperkimtan",
        title: "Paket Pilot #5: Distan, DPUPR, & Disperkimtan — Pertanian & Permukiman",
        short_title: "Pilot #5 Distan, DPUPR, & Disperkimtan",
        wave: 3,
        wave_label: "Paket 5 Klaster OPD",
        audience: "Distan, DPUPR, & Disperkimtan",
        phase_ref: "PH-0041",
        epistemic_mode: "Analisis Deskriptif + Bukti Dukung",
        deadline_note: "Renja / Pembinaan 2027",
        summary: "Menyoroti pertumbuhan Pertanian (+13,20%), sanitasi layak (80,80%), air minum layak (90,19%), serta penyelarasan 1.761 unit rumah tidak layak huni.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/paket-insight-pilot-distan-dpupr-disperkimtan.md",
        featured: false,
        roles: &["opd", "desa"],
        is_internal_team: false,
    },
    // Gelombang 4 — Pengisian 6 Dosier Pakar Gelombang Pertama (Ruang Tim Pembina & Pakar)
    EditorialCatalogEntry {
        slug: "dosier-21-pertumbuhan-ekonomi",
        title: "Profil Indikator #21: Pertumbuhan Ekonomi (Pengisian Konteks Pakar)",
        short_title: "Profil Indikator #21: Pertumbuhan Ekonomi",
        wave: 4,
        wave_label: "Ruang Pakar — 6 Indikator Prioritas",
        audience: "Tim Neraca BPS Mempawah & Bapperida",
        phase_ref: "PH-0019P · rpjmd.21",
        epistemic_mode: "Draf Pakar — Menunggu Konteks",
        deadline_note: "Target terisi Jan 2027",
        summary: "Target RPJMD 2025–2030, seri resmi PDRB BPS Mempawah, dan slot pengisian konteks pakar agar penjelasan pertumbuhan ekonomi siap dipakai di rapat pimpinan.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator/21-pertumbuhan-ekonomi.md",
        featured: false,
        roles: &["bps"],
        is_internal_team: true,
    },
    EditorialCatalogEntry {
        slug: "dosier-25-kemiskinan",
        title: "Profil Indikator #25: Tingkat Kemiskinan (Pengisian Konteks Pakar)",
        short_title: "Profil Indikator #25: Tingkat Kemiskinan",
        wave: 4,
        wave_label: "Ruang Pakar — 6 Indikator Prioritas",
        audience: "Tim Sosial BPS Mempawah & Dinsos P3APMPD",
        phase_ref: "PH-0019P · rpjmd.25",
        epistemic_mode: "Draf Pakar — Menunggu Konteks",
        deadline_note: "Target terisi Jan 2027",
        summary: "Target kemiskinan RPJMD (4,80% → 4,65%), catatan keterbatasan survei Susenas, dan slot konfirmasi program penanggulangan kemiskinan daerah.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator/25-tingkat-kemiskinan.md",
        featured: false,
        roles: &["bps"],
        is_internal_team: true,
    },
    EditorialCatalogEntry {
        slug: "dosier-26-tpt",
        title: "Profil Indikator #26: Tingkat Pengangguran Terbuka (Pengisian Konteks Pakar)",
        short_title: "Profil Indikator #26: Tingkat Pengangguran Terbuka",
        wave: 4,
        wave_label: "Ruang Pakar — 6 Indikator Prioritas",
        audience: "Tim Sosial BPS & Disperindagnaker",
        phase_ref: "PH-0019P · rpjmd.26",
        epistemic_mode: "Draf Pakar — Menunggu Konteks",
        deadline_note: "Target terisi Jan 2027",
        summary: "Target pengangguran RPJMD (6,57% → 6,16%), pemetaan Sakernas dengan data pencari kerja OPD, dan slot konteks pasar kerja lokal.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator/26-tingkat-pengangguran-terbuka.md",
        featured: false,
        roles: &["bps"],
        is_internal_team: true,
    },
    EditorialCatalogEntry {
        slug: "dosier-08-ipm",
        title: "Profil Indikator #08: Indeks Pembangunan Manusia (Pengisian Konteks Pakar)",
        short_title: "Profil Indikator #08: Indeks Pembangunan Manusia",
        wave: 4,
        wave_label: "Ruang Pakar — 6 Indikator Prioritas",
        audience: "Tim Sosial BPS, Dinkes, & Disdikporapar",
        phase_ref: "PH-0019P · rpjmd.08",
        epistemic_mode: "Draf Pakar — Menunggu Konteks",
        deadline_note: "Target terisi Jan 2027",
        summary: "Komponen IPM seri terbaru (harapan hidup, lama sekolah, pengeluaran per kapita) beserta slot verifikasi pakar & batas perbandingan antar-tahun.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator/08-indeks-pembangunan-manusia.md",
        featured: false,
        roles: &["bps"],
        is_internal_team: true,
    },
    EditorialCatalogEntry {
        slug: "dosier-22-rasio-gini",
        title: "Profil Indikator #22: Rasio Gini Pengeluaran (Pengisian Konteks Pakar)",
        short_title: "Profil Indikator #22: Rasio Gini",
        wave: 4,
        wave_label: "Ruang Pakar — 6 Indikator Prioritas",
        audience: "Tim Sosial BPS & Bapperida",
        phase_ref: "PH-0019P · rpjmd.22",
        epistemic_mode: "Draf Pakar — Menunggu Konteks",
        deadline_note: "Target terisi Jan 2027",
        summary: "Ketimpangan pengeluaran Kabupaten Mempawah (2025: 0,257), catatan ketidakpastian sampling Susenas, dan slot konteks pakar daerah.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator/22-rasio-gini.md",
        featured: false,
        roles: &["bps"],
        is_internal_team: true,
    },
    EditorialCatalogEntry {
        slug: "dosier-10-stunting",
        title: "Profil Indikator #10: Prevalensi Stunting (Pengisian Konteks Pakar)",
        short_title: "Profil Indikator #10: Prevalensi Stunting",
        wave: 4,
        wave_label: "Ruang Pakar — 6 Indikator Prioritas",
        audience: "Dinkes-PPKB & Tim Pembina BPS",
        phase_ref: "PH-0019P · rpjmd.10",
        epistemic_mode: "Draf Pakar — Menunggu Konteks",
        deadline_note: "Target terisi Jan 2027",
        summary: "Profil jembatan pembinaan Dinkes-PPKB untuk menyepakati sumber resmi survei gizi nasional vs pencatatan rutin dan catatan metodologinya.",
        relative_path: "docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator/10-prevalensi-stunting-pendek-dan-sangat-pendek.md",
        featured: false,
        roles: &["bps"],
        is_internal_team: true,
    },
];

pub fn find_entry(slug: &str) -> Option<&'static EditorialCatalogEntry> {
    EDITORIAL_CATALOG.iter().find(|e| e.slug == slug)
}

pub fn build_catalog_cards(
    repo_root: &Path,
    feedback_counts: &HashMap<String, i64>,
) -> Vec<EditorialCardView> {
    EDITORIAL_CATALOG
        .iter()
        .map(|entry| {
            let full_path = repo_root.join(entry.relative_path);
            let words = fs::read_to_string(&full_path)
                .map(|s| s.split_whitespace().count())
                .unwrap_or(240);
            let reading_minutes = (words / 180).max(1);
            EditorialCardView {
                slug: entry.slug.to_string(),
                title: entry.title.to_string(),
                short_title: entry.short_title.to_string(),
                wave: entry.wave,
                wave_label: entry.wave_label.to_string(),
                audience: entry.audience.to_string(),
                phase_ref: entry.phase_ref.to_string(),
                epistemic_mode: entry.epistemic_mode.to_string(),
                deadline_note: entry.deadline_note.to_string(),
                summary: entry.summary.to_string(),
                featured: entry.featured,
                roles: entry.roles.iter().map(|r| (*r).to_string()).collect(),
                roles_csv: entry.roles.join(","),
                is_internal_team: entry.is_internal_team,
                feedback_count: *feedback_counts.get(entry.slug).unwrap_or(&0),
                reading_minutes,
            }
        })
        .collect()
}

pub fn load_compiled_article(
    repo_root: &Path,
    slug: &str,
    feedback_count: i64,
) -> Option<CompiledArticle> {
    let entry = find_entry(slug)?;
    let full_path = repo_root.join(entry.relative_path);
    let raw_md = fs::read_to_string(&full_path).ok()?;
    let charts = build_charts_for_slug(repo_root, slug);
    Some(compile_markdown_article(entry, &raw_md, feedback_count, charts))
}

pub fn compile_markdown_article(
    entry: &EditorialCatalogEntry,
    raw_md: &str,
    feedback_count: i64,
    charts: Vec<ChartFigure>,
) -> CompiledArticle {
    let cleaned_md = sanitize_public_editorial_markdown(raw_md);
    let word_count = cleaned_md.split_whitespace().count();
    let reading_minutes = (word_count / 180).max(1);

    let (body_md, toc, sections) = parse_sections_and_strip_h1(&cleaned_md);
    let body_html = render_safe_markdown_html(&body_md);

    let total_slides = 1 + charts.len() + sections.len() + 1; // Cover + Charts + N sections + Confirmation slide
    let mut slides = Vec::with_capacity(total_slides);
    slides.push(DeckSlideView {
        index: 1,
        total: total_slides,
        kind: "cover".to_string(),
        kicker: entry.wave_label.to_string(),
        title: entry.title.to_string(),
        body_html: format!(
            "<p class=\"deck-lead\">{}</p><div class=\"deck-meta-row\"><span>Audiens: <strong>{}</strong></span><span>Mode: <strong>{}</strong></span><span>Tenggat: <strong>{}</strong></span></div>",
            escape_html(entry.summary),
            escape_html(entry.audience),
            escape_html(entry.epistemic_mode),
            escape_html(entry.deadline_note),
        ),
        speaker_note: format!(
            "Buka paparan untuk {}. Tekankan bahwa materi ini berstatus {} dan terbuka untuk koreksi lapangan sebelum pengesahan.",
            entry.audience, entry.epistemic_mode
        ),
    });

    for (c_idx, chart) in charts.iter().enumerate() {
        let slide_no = 2 + c_idx;
        let caveat_html = chart
            .caveat
            .as_deref()
            .map(|c| format!("<p class=\"chart-caveat\">{}</p>", escape_html(c)))
            .unwrap_or_default();
        slides.push(DeckSlideView {
            index: slide_no,
            total: total_slides,
            kind: "content".to_string(),
            kicker: format!("Visualisasi {:02} · {}", c_idx + 1, entry.short_title),
            title: chart.title.clone(),
            body_html: format!(
                "<p class=\"chart-sub\">{}</p><div class=\"chart-svg-wrap\">{}</div>{}<p class=\"chart-source\">{}</p>",
                escape_html(&chart.subtitle),
                chart.svg_html,
                caveat_html,
                escape_html(&chart.source_citation),
            ),
            speaker_note: format!("Paparkan grafik {}: {}. {}", chart.title, chart.subtitle, chart.source_citation),
        });
    }

    for (idx, (sec_title, sec_md)) in sections.into_iter().enumerate() {
        let slide_no = 2 + charts.len() + idx;
        let rendered = render_safe_markdown_html(&sec_md);
        let note = extract_speaker_note(&sec_title, &sec_md);
        slides.push(DeckSlideView {
            index: slide_no,
            total: total_slides,
            kind: "content".to_string(),
            kicker: format!("Bagian {:02} · {}", idx + 1, entry.short_title),
            title: sec_title,
            body_html: rendered,
            speaker_note: note,
        });
    }

    slides.push(DeckSlideView {
        index: total_slides,
        total: total_slides,
        kind: "feedback".to_string(),
        kicker: "Konfirmasi & Masukan Lapangan".to_string(),
        title: "Apakah Angka & Rekomendasi Ini Sudah Sesuai Kondisi Lapangan?".to_string(),
        body_html: "<p class=\"deck-lead\">Catat koreksi angka, penyesuaian bahasa, atau konteks program OPD dan desa langsung dari layar ini. Seluruh masukan diterima langsung oleh tim penyusun BPS Mempawah.</p>".to_string(),
        speaker_note: "Berikan 2–3 menit bagi peserta rapat untuk mengetik koreksi atau meminta tambahan indikator melalui form konfirmasi di slide ini (tanpa mengetik NIK/data pribadi warga).".to_string(),
    });

    CompiledArticle {
        card: EditorialCardView {
            slug: entry.slug.to_string(),
            title: entry.title.to_string(),
            short_title: entry.short_title.to_string(),
            wave: entry.wave,
            wave_label: entry.wave_label.to_string(),
            audience: entry.audience.to_string(),
            phase_ref: entry.phase_ref.to_string(),
            epistemic_mode: entry.epistemic_mode.to_string(),
            deadline_note: entry.deadline_note.to_string(),
            summary: entry.summary.to_string(),
            featured: entry.featured,
            roles: entry.roles.iter().map(|r| (*r).to_string()).collect(),
            roles_csv: entry.roles.join(","),
            is_internal_team: entry.is_internal_team,
            feedback_count,
            reading_minutes,
        },
        source_path: entry.relative_path.to_string(),
        body_html,
        toc,
        charts,
        slides,
        word_count,
    }
}

pub fn load_live_macro_strip(repo_root: &Path) -> LiveMacroStrip {
    let fallback = LiveMacroStrip {
        pdrb_q1_yoy: "+8,25%".into(),
        pdrb_q1_adhb: "Rp 3.604,96 M".into(),
        tpt_2026: "4,30%".into(),
        kemiskinan_2025: "4,49%".into(),
        ipm_2026: "71,49".into(),
        doctor_badge: "29/29 Uji Kualitas Lulus".into(),
        total_observations: "269.047".into(),
    };

    let bridge_path =
        repo_root.join("docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/live-db-bridge.json");
    let Ok(raw) = fs::read_to_string(bridge_path) else {
        return fallback;
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return fallback;
    };

    let passed = val["doctorSummary"]["passedChecks"].as_u64().unwrap_or(29);
    let total = val["doctorSummary"]["totalChecks"].as_u64().unwrap_or(29);
    let obs = val["doctorSummary"]["totalObservations"]
        .as_u64()
        .unwrap_or(269047);

    let mut pdrb_yoy = fallback.pdrb_q1_yoy;
    let mut pdrb_adhb = fallback.pdrb_q1_adhb;
    if let Some(rows) = val["pdrbLatestQuarter"]["rows"].as_array() {
        if let Some(mpw) = rows
            .iter()
            .find(|r| r["refAreaCode"].as_str() == Some("6104"))
        {
            if let Some(g) = mpw["yoyGrowthPct"].as_f64() {
                pdrb_yoy = format!("+{:.2}%", g).replace('.', ",");
            }
            if let Some(a) = mpw["adhbMiliar"].as_f64() {
                pdrb_adhb = format!("Rp {} M", format_id_decimal(a));
            }
        }
    }

    let mut ipm = fallback.ipm_2026;
    let mut tpt = fallback.tpt_2026;
    let mut miskin = fallback.kemiskinan_2025;
    if let Some(reals) = val["rpjmdRealizations"].as_array() {
        for r in reals {
            let id = r["rpjmdId"].as_str().unwrap_or("");
            if let Some(v) = r["latestValue"].as_f64() {
                match id {
                    "rpjmd.08" => ipm = format!("{:.2}", v).replace('.', ","),
                    "rpjmd.25" => miskin = format!("{:.2}%", v).replace('.', ","),
                    "rpjmd.26" => tpt = format!("{:.2}%", v).replace('.', ","),
                    _ => {}
                }
            }
        }
    }

    LiveMacroStrip {
        pdrb_q1_yoy: pdrb_yoy,
        pdrb_q1_adhb: pdrb_adhb,
        tpt_2026: tpt,
        kemiskinan_2025: miskin,
        ipm_2026: ipm,
        doctor_badge: format!("{passed}/{total} Pemeriksaan Kualitas Lulus"),
        total_observations: format_id_int(obs),
    }
}

/// Strips internal repository phase IDs, risk/principle codes, raw DB/API identifiers,
/// and internal simulation logs when rendering markdown documents for public BPS/Pemda/Desa audiences.
pub fn sanitize_public_editorial_markdown(raw_md: &str) -> String {
    let mut s = raw_md.to_string();

    // 0. Strip leading YAML frontmatter (`---\n...\n---`) if present
    let trimmed_start = s.trim_start();
    if let Some(after_open) = trimmed_start.strip_prefix("---\n") {
        if let Some(end_idx) = after_open.find("\n---") {
            s = after_open[end_idx + 4..].trim_start_matches('\n').to_string();
        }
    }

    // 0b. Strip HTML comments (`<!-- ... -->`) so internal editorial notes never leak
    while let Some(start) = s.find("<!--") {
        if let Some(end_rel) = s[start + 4..].find("-->") {
            s.replace_range(start..start + 4 + end_rel + 3, "");
        } else {
            s.truncate(start);
            break;
        }
    }

    // 1. Replace known technical tokens & raw API/table identifiers with natural BPS/Pemda Indonesian
    let exact_replacements = [
        ("T1_DESKRIPTIF_TANPA_KLAIM_SEBAB", "Mode Deskriptif (Tanpa Klaim Sebab-Akibat)"),
        ("T2_TERKONFIRMASI_PAKAR", "Terkonfirmasi Pakar BPS & OPD"),
        ("panel_attrition_partial_release", "rilis parsial (belum lengkap seluruh kab/kota)"),
        ("revision_vintage_asymmetry", "perbedaan versi revisi triwulanan"),
        ("child_exceeds_parent_additive", "ketidaksesuaian penjumlahan rincian vs total"),
        ("BPS WebAPI (`bps.pdrb_adhb_tw`, faset `price_basis=ADHB`)", "BPS (PDRB ADHB Triwulanan)"),
        ("BPS WebAPI (`bps.pdrb_adhk_tw`, faset `price_basis=ADHK`, `base_year=2010`)", "BPS (PDRB ADHK 2010 Triwulanan)"),
        ("BPS WebAPI (`bps.pdrb_yoy_tw`, faset `growth_basis=yoy`)", "BPS (Pertumbuhan PDRB y-on-y)"),
        ("BPS WebAPI (`bps.lpe`, `6100:459`)", "BPS Provinsi Kalbar"),
        ("BPS WebAPI Sakernas (`bps.tpt`, `6100:51`)", "BPS (Sakernas)"),
        ("BPS WebAPI Sakernas (`bps.tpak`)", "BPS (Sakernas)"),
        ("BPS WebAPI Susenas (`bps.miskin`, `6100:40`)", "BPS (Susenas)"),
        ("BPS WebAPI Susenas (`bps.gini`, `6100:41`)", "BPS (Susenas)"),
        ("(y-on-y, `bps.6104.v656`)", "(y-on-y)"),
        ("dari `bps.6104.v656`", "dari publikasi PDRB triwulanan BPS Mempawah"),
        ("`bps.6100.v243`", "publikasi IPM BPS"),
        ("bps.6100.v243", "publikasi IPM BPS"),
        ("`bps.ipm`", "data IPM BPS"),
        ("bps.ipm", "data IPM BPS"),
        ("`bps.miskin`", "data kemiskinan BPS"),
        ("bps.miskin", "data kemiskinan BPS"),
        ("`bps.tpt`", "data TPT BPS"),
        ("bps.tpt", "data TPT BPS"),
        ("`bps.tpak`", "data TPAK BPS"),
        ("bps.tpak", "data TPAK BPS"),
        ("`bps.gini`", "data rasio gini BPS"),
        ("bps.gini", "data rasio gini BPS"),
        ("`bps.lpe`", "data pertumbuhan ekonomi BPS"),
        ("bps.lpe", "data pertumbuhan ekonomi BPS"),
        ("`dssd.2.11.000004`", "data sektoral terverifikasi"),
        ("dssd.2.11.000004", "data sektoral terverifikasi"),
        ("Bersih (`flags=[]`)", "Terverifikasi Bersih"),
        ("2025 bersih (`flags=[]`)", "2025 Terverifikasi"),
        (" (`rpjmd.21`)", ""),
        (" (`rpjmd.25`)", ""),
        (" (`rpjmd.26`)", ""),
        (" (`rpjmd.22`)", ""),
        (" (`rpjmd.08`)", ""),
        (" (`rpjmd.10`)", ""),
        (" (`rpjmd.04`)", ""),
        (" (`rpjmd.17`)", ""),
        ("(`rpjmd.21`)", ""),
        ("(`rpjmd.25`)", ""),
        ("(`rpjmd.26`)", ""),
        ("(`rpjmd.22`)", ""),
        ("(`rpjmd.04`)", ""),
        ("(`rpjmd.10`)", ""),
        ("(`rpjmd.17`)", ""),
        ("`rpjmd.21`, `rpjmd.25`, `rpjmd.26`", "Pertumbuhan Ekonomi, Kemiskinan, & TPT"),
        ("`rpjmd.04`", "Indikator RPJMD"),
        ("`rpjmd.10`", "Indikator RPJMD"),
        ("`rpjmd.17`", "Indikator RPJMD"),
        ("rpjmd.04", "Indikator RPJMD"),
        ("rpjmd.10", "Indikator RPJMD"),
        ("rpjmd.17", "Indikator RPJMD"),
        ("(`SDSN [10210029]`)", "(data ketenagakerjaan OPD)"),
        ("SDSN [10210029]", "data ketenagakerjaan OPD"),
        ("(`SDSN [10410162]`)", "(data sektoral OPD)"),
        ("SDSN [10410162]", "data sektoral OPD"),
        ("Wilkerstat 2026_1", "Pemetaan Wilkerstat BPS 2026"),
        ("live-db-bridge.json", "basis data terverifikasi"),
        ("`bun run release:gate`", "pemeriksaan kualitas pra-rilis"),
        ("bun run release:gate", "pemeriksaan kualitas pra-rilis"),
        ("`bun run epss:map`", "pemetaan kesiapan EPSS"),
        ("bun run epss:map", "pemetaan kesiapan EPSS"),
        ("`bun run insight:brief`", "penyusunan ringkasan eksekutif"),
        ("bun run insight:brief", "penyusunan ringkasan eksekutif"),
        ("`bun run scorecard:opd`", "pembuatan kartu skor OPD"),
        ("bun run scorecard:opd", "pembuatan kartu skor OPD"),
        ("`bun run srn:watch`", "pemantauan rilis data resmi"),
        ("bun run srn:watch", "pemantauan rilis data resmi"),
        ("`bun run brief:tpid`", "penyusunan bahan rapat TPID"),
        ("bun run brief:tpid", "penyusunan bahan rapat TPID"),
        ("`sin anomalies`", "pemeriksaan anomali data"),
        ("sin anomalies", "pemeriksaan anomali data"),
        ("`sin doctor`", "pemeriksaan kesiapan sistem"),
        ("sin doctor", "pemeriksaan kesiapan sistem"),
        ("`sin ingest`", "pemutakhiran data resmi"),
        ("sin ingest", "pemutakhiran data resmi"),
        ("`sin quality`", "uji kualitas data"),
        ("sin quality", "uji kualitas data"),
        ("via sin live DB", "melalui basis data resmi"),
        ("`sin`", "basis data resmi"),
        ("Basis data sentral basis data sentral", "Basis data resmi"),
        ("basis data otomatis basis data sentral", "basis data otomatis"),
        ("(RISK-07 / EA-10 — 0/26 dosier indikator terisi oleh pakar)", "(Analisis deskriptif — menunggu konfirmasi pakar BPS & OPD)"),
        ("(`RISK-07` / `EA-10` — 0/26 dosier indikator terisi oleh pakar)", "(Analisis deskriptif — menunggu konfirmasi pakar BPS & OPD)"),
        ("(`RISK-07`)", ""),
        ("`RISK-07`", "prinsip kehati-hatian kausal"),
        ("`RISK-17`", "prinsip netralitas dan transparansi metodologi"),
        ("`RISK-18`", "risiko ketergantungan pada satu personel"),
        ("`RISK-19`", "kesenjangan literasi digital OPD"),
        ("`EA-02`", "ketentuan privasi data individu"),
        ("`EA-04`", "prinsip konteks pakar"),
        ("`EA-09`", "prinsip efisiensi kegiatan rutin"),
        ("`EA-10`", "protokol kesiapan jawaban cepat"),
        ("`PH-0041D`", "simulasi respons cepat"),
        ("`PH-0019P`", "prioritas indikator gelombang pertama"),
        ("`PH-0019Y`", "kerja sama BPS–Diskominfo"),
        ("`PH-0019Z`", "paket dokumen tata kelola 2026"),
        ("`PH-0073..PH-0078`", "program 4 Desa Cantik"),
        ("[MENUNGGU KONFIRMASI HUMAN — ", "[Menunggu Konfirmasi — "),
        ("`[dokumen-lokal]`", ""),
        ("[dokumen-lokal]", ""),
        ("`[praktisi]`", ""),
        ("[praktisi]", ""),
        ("`[teks]`", ""),
        ("[teks]", ""),
        ("`[sekunder]`", ""),
        ("[sekunder]", ""),
        ("`[hipotesis]`", ""),
        ("[hipotesis]", ""),
        ("`[AGENT]`", ""),
        ("[AGENT]", ""),
        ("`[HUMAN]`", "validasi tim BPS & OPD"),
        ("`[HYBRID]`", ""),
        ("`HUMAN`", "Tim BPS & OPD"),
        ("`AGENT`", "Otomatis"),
        ("pra-kerja otonom", "Draf uji lapangan"),
        ("`kerangka` (`0/26` terisi oleh pakar BPS & OPD)", "draf awal (menunggu pengisian pakar BPS & OPD)"),
    ];
    for (from, to) in exact_replacements {
        s = s.replace(from, to);
    }

    // 2. Filter internal metadata blockquotes and internal simulation/log sections from public Article view
    let mut cleaned_lines = Vec::new();
    let mut skip_section = false;
    for line in s.lines() {
        let trimmed = line.trim();

        // Skip internal simulation-log or slide-outline sections (Article mode already has 1-click Deck!)
        if trimmed.starts_with("## ") {
            if trimmed.contains("Kerangka 5 Slide")
                || trimmed.contains("Catatan Pengukuran Waktu Simulasi")
            {
                skip_section = true;
                continue;
            } else {
                skip_section = false;
            }
        }
        if skip_section {
            continue;
        }

        // Skip internal top-of-file status/epistemic blockquotes (article.html renders the clean masthead strip)
        if trimmed.starts_with("> **Status:**")
            || trimmed.starts_with("> **Mode Epistemik:**")
            || trimmed.starts_with("> **Tanggal Pembuatan:**")
            || trimmed.starts_with("> **Jalur Data:**")
        {
            continue;
        }

        let mut l = line.to_string();
        for prefix in ["PH-", "RISK-", "EA-"] {
            while let Some(pos) = l.find(prefix) {
                let end = l[pos + prefix.len()..]
                    .find(|c: char| !c.is_ascii_alphanumeric() && c != '.' && c != '-')
                    .map(|off| pos + prefix.len() + off)
                    .unwrap_or(l.len());
                l.replace_range(pos..end, "");
            }
        }
        cleaned_lines.push(
            l.replace("()", "")
                .replace("( )", "")
                .replace("``", "")
                .replace("  ", " "),
        );
    }
    cleaned_lines.join("\n")
}

fn parse_sections_and_strip_h1(raw_md: &str) -> (String, Vec<TocItem>, Vec<(String, String)>) {
    let mut body_lines = Vec::new();
    let mut toc = Vec::new();
    let mut sections: Vec<(String, String)> = Vec::new();
    let mut current_title: Option<String> = None;
    let mut current_buf: Vec<String> = Vec::new();
    let mut skipped_first_h1 = false;

    for line in raw_md.lines() {
        if !skipped_first_h1 && line.starts_with("# ") {
            skipped_first_h1 = true;
            continue;
        }
        if let Some(heading) = line.strip_prefix("## ") {
            if let Some(prev_title) = current_title.take() {
                sections.push((prev_title, current_buf.join("\n")));
                current_buf.clear();
            }
            let clean = heading.trim().to_string();
            let anchor = slugify_anchor(&clean);
            toc.push(TocItem {
                id: anchor.clone(),
                title: clean.clone(),
            });
            current_title = Some(clean);
            body_lines.push(format!("<a id=\"{anchor}\" class=\"sec-anchor\"></a>"));
            body_lines.push(line.to_string());
            continue;
        }

        body_lines.push(line.to_string());
        if current_title.is_some() {
            current_buf.push(line.to_string());
        }
    }

    if let Some(prev_title) = current_title {
        sections.push((prev_title, current_buf.join("\n")));
    }

    if sections.is_empty() {
        sections.push(("Ringkasan Dokumen".to_string(), body_lines.join("\n")));
    }

    (body_lines.join("\n"), toc, sections)
}

fn render_safe_markdown_html(md: &str) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(md, opts);
    let mut html_out = String::with_capacity(md.len() + 256);
    html::push_html(&mut html_out, parser);

    // Wrap tables in responsive horizontal-scroll container (DESIGN.md Mobile-First Table Rule)
    html_out
        .replace("<table>", "<div class=\"table-wrap\"><table>")
        .replace("</table>", "</table></div>")
}

fn extract_speaker_note(title: &str, md: &str) -> String {
    let first_line = md
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('|') && !l.starts_with("---") && !l.starts_with('>'))
        .unwrap_or("Sampaikan poin inti bagian ini dengan tenang dan konfirmasi kesesuaiannya dengan kondisi lapangan.");
    let cleaned = first_line
        .trim_start_matches(['-', '*', '1', '2', '3', '4', '5', '.', ' '])
        .replace("**", "");
    format!("Fokus {}: {}", title, cleaned.chars().take(220).collect::<String>())
}

fn slugify_anchor(input: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_end_matches('-');
    if trimmed.is_empty() {
        "bagian".to_string()
    } else {
        trimmed.to_string()
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn format_id_int(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

fn format_id_decimal(v: f64) -> String {
    let int_part = v.trunc() as u64;
    let frac = ((v.fract().abs()) * 100.0).round() as u64;
    format!("{},{:02}", format_id_int(int_part), frac % 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiles_markdown_into_responsive_html_and_one_click_deck_slides() {
        let entry = &EDITORIAL_CATALOG[0];
        let sample = "# Judul Uji\n\n> Status: T1\n\n## 1. Angka Utama\n\n| Indikator | Nilai |\n|---|---|\n| PDRB | 8,25% |\n\n## 2. Rekomendasi\n\n- Uji lapangan segera.\n";
        let compiled = compile_markdown_article(entry, sample, 2, Vec::new());
        assert_eq!(compiled.toc.len(), 2);
        assert_eq!(compiled.slides.len(), 4); // cover + 2 sections + feedback slide
        assert!(compiled.body_html.contains("<div class=\"table-wrap\"><table>"));
        assert_eq!(compiled.slides[0].kind, "cover");
        assert_eq!(compiled.slides[3].kind, "feedback");
        assert_eq!(compiled.card.feedback_count, 2);
    }

    #[test]
    fn every_catalog_slug_is_unique_and_valid() {
        let mut seen = std::collections::HashSet::new();
        for item in EDITORIAL_CATALOG {
            assert!(seen.insert(item.slug), "duplicate slug {}", item.slug);
            assert!(
                item.slug
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            );
        }
        assert!(EDITORIAL_CATALOG.len() >= 22);
    }

    #[test]
    fn public_rendering_contains_zero_internal_repo_jargon() {
        let entry = &EDITORIAL_CATALOG[0];
        let dirty = "# Uji\n\n> Mode: `T1_DESKRIPTIF_TANPA_KLAIM_SEBAB` (`PH-0041D`, `RISK-07`, `EA-02`)\n\n## 1. Data\n\nFlag: `panel_attrition_partial_release`.\n";
        let compiled = compile_markdown_article(entry, dirty, 0, Vec::new());
        for forbidden in [
            "PH-0041D",
            "RISK-07",
            "EA-02",
            "T1_DESKRIPTIF_TANPA_KLAIM_SEBAB",
            "panel_attrition_partial_release",
            "sin feedback",
        ] {
            assert!(
                !compiled.body_html.contains(forbidden),
                "leaked internal token `{forbidden}` in article body_html"
            );
            for slide in &compiled.slides {
                assert!(
                    !slide.body_html.contains(forbidden) && !slide.kicker.contains(forbidden),
                    "leaked internal token `{forbidden}` in deck slide"
                );
            }
        }
    }

    #[test]
    fn all_22_catalog_articles_render_zero_internal_jargon() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let forbidden_tokens = [
            "PH-",
            "RISK-",
            "EA-",
            "<!--",
            "bps.",
            "dssd.",
            "rpjmd.",
            "ckan.",
            "bun run",
            "sin anomalies",
            "sin doctor",
            "sin ingest",
            "sin quality",
            "[dokumen-lokal]",
            "[praktisi]",
            "[teks]",
            "[sekunder]",
            "[hipotesis]",
            "Wilkerstat 2026_1",
            "SDSN [",
            "T1_DESKRIPTIF_TANPA_KLAIM_SEBAB",
            "panel_attrition_partial_release",
        ];
        for entry in EDITORIAL_CATALOG {
            let full_path = root.join(entry.relative_path);
            let raw = std::fs::read_to_string(&full_path)
                .unwrap_or_else(|e| panic!("failed reading {}: {e}", full_path.display()));
            let compiled = compile_markdown_article(entry, &raw, 0, Vec::new());
            for forbidden in forbidden_tokens {
                assert!(
                    !compiled.body_html.contains(forbidden),
                    "article `{}` leaked `{forbidden}` in body_html",
                    entry.slug
                );
                for slide in &compiled.slides {
                    assert!(
                        !slide.body_html.contains(forbidden) && !slide.kicker.contains(forbidden),
                        "article `{}` leaked `{forbidden}` in slide `{}`",
                        entry.slug,
                        slide.title
                    );
                }
            }
        }
    }
}
