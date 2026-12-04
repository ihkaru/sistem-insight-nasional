# Visualisasi Arsitektur As-Is — Sistem Insight Nasional (Studi Kasus: Kab. Mempawah)

Dokumen ini menyajikan representasi visual **kondisi As-Is saat ini** agar dapat langsung dibaca di GitHub Markdown tanpa memerlukan server Docusaurus lokal. Sumber kebenaran terstruktur (*Architecture-as-Code*) tetap berada pada [`architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json`](../../architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json), sementara dokumentasi MDX turunan otomatis dari `calm docify` tersedia di [`docs/architecture/as-is-generated/docs/index.md`](as-is-generated/docs/index.md).

---

## 1. Peta Ekosistem As-Is 6 Tingkat (Nasional hingga Desa/Kelurahan)

Diagram berikut memetakan **25 pemeran lintas tingkat pemerintahan** dan **36 sistem/layanan/aset data utama** (termasuk ekosistem SDI, SIPD e-Walidata dan modul perencanaan, `SP2KP Kemendag`, `INATRADE-OSS`, `TPID Intelligence Core / harga-api`, `SE2026 FASIH/IPAS`, & kerangka spasial `Wilkerstat 2026_1`) yang berjalan secara paralel pada kondisi saat ini (*As-Is*), beserta titik gesekan utama (*pain points*).

```mermaid
flowchart TB
    subgraph T1["Tingkat 1: Nasional (Pusat)"]
        A_BPS["BPS RI - Pembina Data Statistik"]
        A_BAPPENAS["Bappenas - Koordinator Forum SDI"]
        A_KEMENDAGRI["Kemendagri - Walidata & Pembina Pemda"]
        A_BIG["BIG - Pembina Data Geospasial"]
        A_KEMENKEU["Kemenkeu - Pembina Data Keuangan"]
        A_KEMENDES["Kemendes PDT - Pembina Data Desa"]

        S_WEBAPI["WebAPI & SDMX BPS - StatCan/JSON/XML"]
        S_INDAH["INDAH BPS - Metadata MS-Keg/Var/Ind"]
        S_ROMANTIK["ROMANTIK v3 - Rekomendasi Statistik"]
        S_SPESIAL["SPESIAL BPS - Pembinaan PSS"]
        S_EPSS["SIMBATIK EPSS - Evaluasi IPS"]
        S_DTSEN["DTSEN - Data Tunggal Inpres 4/2025"]
        S_SDI["data.go.id - Portal SDI Nasional"]
        S_SIPD["SIPD-RI Modul e-Walidata"]
        S_JIGN["JIGN & Ina-Geoportal BIG"]
        S_SIKD["SIKD Kemenkeu"]
        S_PRODESKEL["Prodeskel & SDGs Desa"]
    end

    subgraph T2["Tingkat 2: Provinsi (61 Kalimantan Barat)"]
        A_BPS_PROV["BPS Prov. Kalbar"]
        A_WALI_PROV["Diskominfo Kalbar - Walidata Provinsi"]
        S_PORTAL_PROV["data.kalbarprov.go.id - CKAN Provinsi"]
    end

    subgraph T3["Tingkat 3: Kabupaten (61.02 Mempawah)"]
        A_BPS_KAB["BPS Kab. Mempawah - Pembina Statistik Daerah"]
        A_WALI_KAB["Diskominfo Mempawah - Walidata Daerah"]
        A_BAPPERIDA["Bapperida Mempawah - Koordinator Forum SDI"]
        S_ONEDA["Bank Oneda - satudata.mempawahkab.go.id"]
        S_JDIH["jdih.mempawahkab.go.id - WAF aaPanel"]
        D_FILES["3.915 File CSV/XLS/XLSX Terfragmentasi"]
    end

    subgraph T4["Tingkat 4-6: Kecamatan, 23 OPD, dan 67 Desa/Kelurahan"]
        A_KEC["9 Kecamatan - Walidata Pendukung"]
        A_OPD["23 OPD Mempawah - Produsen Data"]
        A_DESA["60 Desa & 7 Kelurahan - Pemdes & Desa Cantik"]
    end

    %% Aliran Produsen Data ke Multi-Portal (Beban Input Ganda)
    A_OPD -->|"Upload manual via 426 dataset"| S_ONEDA
    S_ONEDA --> D_FILES
    A_OPD -->|"Input ulang DSSD terpisah - beban ganda"| S_SIPD
    A_OPD -->|"Ajukan MS-Keg / Rekomendasi"| S_ROMANTIK
    A_OPD -->|"Submit Metadata Statistik"| S_INDAH
    A_OPD -->|"Unggah bukti dukung EPSS"| S_EPSS

    %% Aliran Desa & Kecamatan
    A_DESA -->|"Kompilasi administratif"| A_KEC
    A_KEC -->|"Rekapitulasi sektoral kecamatan"| A_WALI_KAB
    A_DESA -->|"Input langsung"| S_PRODESKEL

    %% Aliran Pembinaan & Sinkronisasi
    A_BPS_KAB -->|"Pembinaan TPSS & Desa Cantik"| S_SPESIAL
    A_BPS_KAB -->|"Penilaian IPS As-Is 2,558"| S_EPSS
    A_BPS_KAB -.->|"Bimbingan & Rekomendasi"| A_OPD
    A_WALI_KAB <-->|"Koordinasi Forum SDI"| A_BAPPERIDA
    S_ONEDA -.->|"Panen CKAN parsial"| S_PORTAL_PROV
    S_PORTAL_PROV -.->|"Federasi nasional parsial"| S_SDI
    S_SIPD -->|"Portal e-Walidata Kemendagri"| A_KEMENDAGRI
    A_BPS_PUSAT["Data BPS Pusat"] -.->|"Terpisah tanpa unified semantic join"| S_WEBAPI

    %% Highlight Pain Points
    P1["Celah As-Is 1: Input ganda OPD Bank Oneda vs SIPD vs INDAH"]
    P2["Celah As-Is 2: 3.915 file tidak tervalidasi skema - tanpa konteks pakar"]
    P3["Celah As-Is 3: Indikator EPSS 30302, 20501, 20502 masih skor 1"]
    D_FILES --- P2
    S_SIPD --- P1
    S_EPSS --- P3
```

---

## 2. Alur Proses As-Is 1: Publikasi OPD & Input Ganda SIPD e-Walidata

Menggambarkan dua alur paralel (`flow-as-is-publikasi-opd` dan `flow-as-is-dssd-sipd-ewalidata`) di mana OPD harus memasukkan data yang sama ke kanal yang berbeda tanpa mesin validasi skema otomatis ataupun pasangan konteks pakar lapangan.

```mermaid
sequenceDiagram
    autonumber
    actor OPD as "23 OPD Mempawah (Produsen Data)"
    participant ONEDA as "Bank Oneda (CKAN Mempawah)"
    participant FILES as "3.915 File CSV/XLS/XLSX"
    participant SIPD as "SIPD-RI Modul e-Walidata"
    participant WALI as "Diskominfo Mempawah (Walidata)"
    participant BPS as "BPS Kab. Mempawah (Pembina Data)"
    participant PROV as "Portal SDI Kalbar & data.go.id"

    rect rgb(245, 248, 255)
        Note over OPD,PROV: Jalur A — Publikasi Sektoral di Bank Oneda (426 Dataset / 3.915 Resource)
        OPD->>ONEDA: Unggah file CSV/XLSX mentah tanpa kontrak skema baku
        ONEDA->>FILES: Simpan 3.915 file dengan variasi tipe huruf & struktur header
        OPD->>WALI: Koordinasi verifikasi manual (tanpa automated quality gate)
        WALI-->>PROV: Federasi CKAN parsial (banyak file tidak seragam untuk analisis lintas-OPD)
    end

    rect rgb(255, 248, 240)
        Note over OPD,BPS: Jalur B — Pengisian DSSD di SIPD-RI e-Walidata (Beban Ganda)
        OPD->>SIPD: Input ulang indikator DSSD secara manual di portal Kemendagri
        WALI->>SIPD: Verifikasi Walidata daerah di lingkungan Kemendagri
        BPS->>SIPD: Pendampingan kualitas & pembinaan statistik sektoral
        Note over OPD,BPS: Celah: Tidak ada jembatan otomatis Bank Oneda <-> SIPD e-Walidata maupun konteks pakar (break-in-series, RSE/DEFF)
    end
```

---

## 3. Alur Proses As-Is 2: Pembinaan TPSS SPESIAL & Evaluasi EPSS

Memvisualisasikan alur `flow-as-is-pembinaan-epss-spesial` beserta akar masalah skor EPSS Kabupaten Mempawah tahun 2026 (skor arsip `IPS = 2,558` — predikat **Cukup**, hasil terbaru menurut praktisi 2,90, dengan **10 indikator berskor 1** termasuk `30302` Data Prioritas, `20501` Pengolahan Data, dan `20502` Analisis Data, menuju target **Lokus Emas 2028** di BPKAD & DPMPTSPKUKM).

```mermaid
sequenceDiagram
    autonumber
    actor BPS as "BPS Kab. Mempawah (Pembina TPSS)"
    participant SPESIAL as "Aplikasi SPESIAL BPS"
    participant ROMANTIK as "ROMANTIK v3"
    participant INDAH as "INDAH BPS"
    actor OPD as "OPD / Lokus EPSS Mempawah"
    participant EPSS as "SIMBATIK EPSS BPS"

    BPS->>SPESIAL: Laksanakan pembinaan statistik sektoral (target TPSS 99,09)
    BPS->>OPD: Bimtek 11 Modul PSS (MS-Keg, MS-Var, MS-Ind, Rekomendasi, GSBPM)
    OPD->>ROMANTIK: Ajukan rekomendasi kegiatan statistik (sering terlambat/parsial)
    OPD->>INDAH: Daftarkan metadata statistik sektoral (belum merata di seluruh OPD)
    OPD->>EPSS: Unggah bukti dukung 38 indikator pada 5 domain EPSS
    BPS->>EPSS: Penilaian Tim Penilai Internal (TPI SK 500.14.1/133/2026) -> Pleno
    Note over OPD,EPSS: Hasil 2026: IPS = 2,558 | 10 indikator masih skor 1 (30302, 20501, 20502, dst.)
    Note over BPS,OPD: Celah Utama: Bukti pengolahan & analisis data (20501/20502) belum terdorong oleh pemakaian analitik nyata
```

---

## 4. Alur Proses As-Is 3: Pemantauan Pasar SP2KP & Koordinasi TPID Inflasi Mempawah

Memvisualisasikan alur `flow-as-is-sp2kp-dan-tpid-inflasi` berbasis `UU 7/2014`, `PP 5/2020`, `Keppres 23/2017`, `Permendag 3/2023`, `Permendag 41/2025`, serta ambang **HET/HAP** (`Perbadan 12/2024` terarsip, `Kepka Bapanas 299/2025` dan nilai HET Minyakita belum diarsipkan), sekaligus memperlihatkan celah keterputusan (*As-Is silo gap*) terhadap data stok `INATRADE`, usaha `SE2026`, dan rumah tangga rentan `DTSEN`.

```mermaid
sequenceDiagram
    autonumber
    actor PU as "Pelaku Usaha Bapokting Mempawah"
    actor ENUM as "Petugas Pasar Sebukit Rama (pasar_id 517)"
    participant INATRADE as "INATRADE-OSS (Permendag 41/2025)"
    participant SP2KP as "SP2KP & SISP Kemendag"
    participant DISDAG as "Disperindag Kalbar & Ditjen PDN"
    participant HARGA as "TPID Engine (harga-api / As-Is 503)"
    actor TPID as "TPID Mempawah, BI, Bapperida, & BPS"

    PU-->>INATRADE: Lapor distribusi & stok bulanan (tgl 15 via SSO OSS, terpisah dari SP2KP)
    ENUM->>PU: Catat harga transaksi harian 3 pedagang di Pasar Sebukit Rama
    ENUM->>SP2KP: Input SP2KP sebelum 11.00 WIB + alasan gejolak >=5% & geo-tag SISP
    DISDAG->>SP2KP: Verifikasi berjenjang (status_verifikasi_1..2) pada 33 pasar Kalbar
    SP2KP-->>HARGA: Cron tarik /trx/harga-harian publik (kode KBKI & COICOP-10) + strip PII user
    Note over HARGA: Evaluasi HET Zona 2 Kalbar, HAP 9 komoditas, CV volatilitas 90d, & cuaca regional
    HARGA-->>TPID: Brief top-movers & sinyal deviasi HET/HAP (status layanan As-Is: 503/offline)
    Note over TPID,INATRADE: Celah Makro-Mikro: Harga pasar tunggal (pasar_id 517) belum tersambung ke stok INATRADE, SE2026, & DTSEN
```

---

## 5. Alur Proses As-Is 4: Siklus Perencanaan, Penganggaran, & Pelaporan Daerah (Titik Tunggangan *Sekali Dayung*)

Memvisualisasikan alur `flow-as-is-siklus-perencanaan-penganggaran-lppd`. Tenggat dikutip dari teks `Permendagri 86/2017`, `PP 12/2019`, `PP 13/2019`, dan `Permendagri 14/2026` ([`siklus-perencanaan-penganggaran-dan-pelaporan-daerah.md`](../references/01-nasional/regulasi/siklus-perencanaan-penganggaran-dan-pelaporan-daerah.md)). Prinsip `EA-09` menuntut keluaran sistem menempel di tiap tahap ini, bukan membuat agenda baru.

```mermaid
sequenceDiagram
    autonumber
    participant KEMENDAGRI as "Kemendagri (SIPD)"
    actor OPD as "23 OPD Mempawah"
    actor BAPPERIDA as "Bapperida (Forum PD dan Musrenbang)"
    actor BUPATI as "Bupati Mempawah"
    actor DPRD as "DPRD Mempawah"
    actor INSP as "Inspektorat"

    KEMENDAGRI-->>BAPPERIDA: Pedoman RKPD tahunan dan kanal SIPD
    OPD->>BAPPERIDA: Rancangan Renja dan indikator (surat edaran paling lambat minggu ke-2 Feb)
    BAPPERIDA->>BUPATI: Musrenbang kab paling lambat minggu ke-4 Mar, RKPD ditetapkan Jun
    BUPATI->>DPRD: KUA-PPAS paling lambat minggu ke-2 Jul, sepakat paling lambat minggu ke-2 Agu
    BUPATI->>DPRD: Raperda APBD disetujui paling lambat 1 bulan sebelum tahun anggaran
    INSP->>OPD: Validasi data indikator LPPD
    BUPATI->>DPRD: LKPJ dan LPPD paling lambat 3 bulan setelah tahun anggaran berakhir
    Note over OPD,DPRD: Titik tunggangan MVI - lembar bahan Renja (Jan-Feb), lampiran capaian LPPD (Mar), eviden anggaran statistik (Jul-Agu)
```

---

## 6. Peta Transisi Menuju Horizon Regulasi & Arsitektur Target (Konsep Awal Sebelum Desain To-Be)

Diagram berikut merangkum bagaimana model **As-Is** yang sudah lengkap dipetakan saat ini berhadapan dengan horizon perubahan hukum masa depan sebelum kita menyusun spesifikasi **To-Be** dalam FINOS CALM.

```mermaid
flowchart LR
    subgraph ASIS["Kondisi As-Is Terpetakan (Saat Ini)"]
        A1["Perpres 39/2019 SDI + UU 16/1997 Statistik"]
        A2["Perbup Mempawah 70 & 71 Tahun 2020"]
        A3["Data terpisah: Bank Oneda, SIPD e-Walidata, WebAPI BPS, INDAH"]
        A4["Analisis manual sporadis + 10 indikator EPSS skor 1"]
    end

    subgraph HORIZON["Horizon Regulasi & Transformasi (2025-2027+)"]
        H1["UU Satu Data Indonesia - Disahkan DPR 6 Okt 2026"]
        H2["RUU Perubahan UU Statistik - Kemandirian & Peran BPS"]
        H3["Inpres 4/2025 DTSEN + Perpres 82/2023 GovTech"]
        H4["Pembinaan Statistik Sektoral Mempawah 2027 & Lokus Emas 2028"]
    end

    subgraph TOBE_CONCEPT["Arah Target To-Be (Belum Dimodelkan di CALM)"]
        T1["Anti-Fragile Registry ID - tahan perubahan UU/nomenklatur OPD"]
        T2["Context-Paired Data Pipeline: SDMX + CKAN + SIPD + Pakar Lapangan"]
        T3["Coding Agent Insight Engine dengan Guardrail RSE/DEFF & UU PDP"]
        T4["Feedback Loop Otomatis: Insight -> Bukti GSBPM/EPSS 20501/20502"]
    end

    ASIS --> HORIZON --> TOBE_CONCEPT
```
