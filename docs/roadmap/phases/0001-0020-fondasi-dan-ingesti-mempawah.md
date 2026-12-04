# Fase `PH-0001` – `PH-0020B`: Kondisi As-Is Penuh, Audit Data Terbuka, & Ingesti Lapangan Mempawah

**Rentang Waktu Estimasi:** Bulan 1–3 (`2026 Q4 – 2027 Q1`)  
**Status Saat Ini:** Fondasi awal, CALM As-Is + 58 SVG, mayoritas regulasi nasional/provinsi/daerah, 26 Target RPJMD KEM-PPKF, audit 23 CKAN Mempawah & Kalbar, serta kamus JSON SDSN **SELESAI**. Tersisa pendalaman profil teknis berkas CKAN, data fiskal DJPK, dan dokumen yang memerlukan akses manual/kredensial.

---

## Wave 0: Inisiasi & Arsitektur As-Is (`[AGENT]` — Selesai)

- [x] **`PH-0001` `[AGENT]`** Inisialisasi repositori, `@finos/calm-cli`, dan skill AI (`claude` & `codex`).
- [x] **`PH-0002` `[AGENT]`** Riset awal kerangka hukum SSN/SDI/SPBE/UU PDP serta Perbup Mempawah 70 & 71/2020.
- [x] **`PH-0003` `[AGENT]`** Probe teknis API `satudata.mempawahkab.go.id`, `data.kalbarprov.go.id`, `jdih.mempawahkab.go.id`, dan portal BPS.
- [x] **`PH-0004` `[AGENT]`** Bangun struktur folder 6 tingkatan (`docs/references/`) dan `actor-registry.json` berbasis `entity_id` kanonis.
- [x] **`PH-0005` `[AGENT]`** Tetapkan 8 Prinsip EA, 12 Risiko, model **FINOS CALM As-Is** (14 pemeran, 14 sistem, 3 flow, 3 kontrol) lulus `calm validate --strict`, plus 4 diagram Mermaid kurasi & 58 SVG `calm docify --export-diagrams svg`.

---

## Wave 1A: Tarikan Mandiri & Audit Data Terbuka (`[AGENT]` — Sebagian Besar Selesai, Sisa Bisa Cepat)

- [x] **`PH-0006` `[AGENT]`** Unduh & ekstrak 24+ PDF regulasi resmi nasional, provinsi Kalbar, dan Kab. Mempawah (`UU 16/1997`, `PP 51/1999`, `Perpres 39/2019`, `UU 27/2022 PDP`, `Inpres 4/2025 DTSEN`, `Permendagri 70/2019 & 5/2024`, `Kepmendagri 050-5889`, `Perban BPS 4/2019, 4/2020, 5/2020, 3/2022, 10/2023`, `Kepka 846/2024 & 996/2025 Batang Tubuh`, `RUU Statistik Draft I Baleg 2025`, `Pergub Kalbar 119/2019`, `SK Bupati 391/2019`, `Perbup 53/2020`, `Perda 3/2024 RPJPD`, `Perda 3/2025 RPJMD`, `Draft Rencana Aksi SDI 2024–2026`).
- [x] **`PH-0007` `[AGENT]`** Ekstrak dan kurasi 11 modul PSS 2026, 7 PDF pelatihan ROMANTIK v3 2026, paparan SDSN Prof. Setia Pramana, kamus JSON SDSN (`1.182` SDS, `648` konsep, `164` klasifikasi), materi interviu & LK EPSS/TPSS 2026, serta prosedur pemeriksaan estimasi & `RSE`.
- [x] **`PH-0013` `[AGENT]`** Audit penuh CKAN `satudata.mempawahkab.go.id` (**426 dataset**, **3.915 resource**, **23 organisasi**) dan `data.kalbarprov.go.id` (**15.204 dataset**, **332 kecocokan Mempawah**).
- [x] **`PH-0013B` `[AGENT]`** Arsipkan & petakan **26 Target Indikator Tujuan & Sasaran RPJMD Mempawah 2025–2029 (Tabel 3.3 KEM-PPKF)** langsung ke 23 organisasi CKAN dan kode SDSN.
- [ ] **`PH-0013C` `[AGENT - Cepat]`** ***Schema Profiling* 3.915 Berkas Aktual Bank Oneda:** Unduh sampel representatif berkas XLSX/CSV (prioritas 5 OPD: `Dinkes-PPKB`, `Distan KPKP`, `RSUD dr. Rubini`, `DPMPTSPKUKM`, `BPKAD`) untuk memetakan variasi header bertingkat, sel tergabung (*merged cells*), pemisah ribuan, dan entitas kolom wilayah.
- [ ] **`PH-0013D` `[AGENT - Cepat]`** **Ingesti Konteks Fiskal Daerah (`DJPK Kemenkeu / APBD`):** Tarik data realisasi APBD, PAD, dan TKDD/Dana Desa Kabupaten Mempawah (`djpk.kemenkeu.go.id`) sebagai pasangan analitik bagi `BPKAD` (*Lokus Emas 2028*).
- [ ] **`PH-0013E` `[AGENT - Cepat]`** **Kurasi Awal 23 OPD & 4 Desa Cantik dari Arsip Lokal:** Ekspor pemetaan awal variabel unggulan 23 OPD (`Kamus SDS Hari 2`) ke profil awal `opd-dinas/` serta kurasi profil/SOP 4 *Desa Cantik* (`Sejegi`, `Pasir Palembang`, `Pasir Wan Salim`, `Sungai Bakau Kecil`) ke `04-desa-kelurahan/61.02-mempawah/`.
- [ ] **`PH-0015A` `[AGENT]`** *(Selesai 64/67)* Lengkapi **3 kode BPS desa hilang (`Bum-bun`, `Pentek`, `Semudun`)** dan tambahkan batas poligon GeoJSON 9 kecamatan & 67 desa/kelurahan dari arsip Wilkerstat/BIG ke [`master-kode-wilayah-10digit.md`](../../references/04-desa-kelurahan/61.02-mempawah/master-kode-wilayah-10digit.md).

---

## Wave 1B: Pengumpulan Manual, Izin Sistem, & Kerja Sama Lapangan (`[HUMAN]` — Minggu s.d. Berbulan-bulan)

> Fase-fase berikut menjadi penyumbang durasi terlama karena bergantung pada sesi browser, hak akses pimpinan instansi, atau koordinasi tatap muka.

- [ ] **`PH-0008` `[HUMAN]`** Lengkapi sisa PDF yang tidak dapat ditarik CLI: PDF resmi Juknis PSS/TPSS dari SPA `https://jdih.bps.go.id/`, berkas **SK TPI EPSS `500.14.1/133/DISKOMINFO/2026`**, **RKPD tahunan**, dan **Daftar Data Prioritas** dari `https://jdih.mempawahkab.go.id/` (WAF `aaPanel`), serta dokumentasi internal **INDAH / SDMX BPS** dari `https://indah.bps.go.id/`.
- [ ] **`PH-0010` `[HUMAN]`** Kumpulkan tautan video YouTube bimtek resmi BPS RI/SDI/SDMX/EPSS pilihan, lalu serahkan ke **`PH-0011` `[AGENT]`** untuk ekstraksi transkrip ke `01-nasional/transkrip-video/`.
- [ ] **`PH-0012` `[HUMAN]`** Daftarkan/ambil **`BPS_WEBAPI_KEY`** di `https://webapi.bps.go.id/` -> memicu **`PH-0014` `[AGENT]`** menarik katalog seluruh indikator BPS domain `6104` (Mempawah) dan `6100` (Kalbar).
- [ ] **`PH-0016` `[HUMAN]`** Pertemuan koordinasi resmi dengan **Diskominfo (Walidata)** dan **Bapperida (Koordinator Forum SDI)** Mempawah untuk: (1) memperoleh lampiran kesepakatan data e-Walidata (`https://drive.google.com/drive/folders/1yN8e22Uk8whD8cbUHbCiEJc1DBjklVl`), (2) memperoleh **ekspor aktual DSSD dari `sipd-ri.kemendagri.go.id`**, dan (3) menyepakati daftar data prioritas analitik daerah.
- [ ] **`PH-0017` `[HYBRID]`** Lengkapi profil operasional 23 OPD secara bertahap (prioritas Gelombang Awal: **2 Lokus Emas 2028 `BPKAD` & `DPMPTSPKUKM`**, ditambah `Dinkes-PPKB`, `Disperindagnaker`, `Distan KPKP`, `DINSOSPPPAPMPEMDES`) dan catat **4 OPD yang belum mengisi LK-01** (`dinsospppapmpemdes`, `dinas-perpustakaan-dan-kearsipan`, `badan-perencanaan-pembangunan-daerah`, `sekretariat-daerah`).
- [ ] **`PH-0018` `[HUMAN]`** Wawancarai pakar statistik BPS Mempawah dan penanggung jawab data/operator OPD prioritas mengenai definisi lapangan, *break-in-series*, keterlambatan input, dan pertanyaan kebijakan Bupati/Kepala Dinas -> **`PH-0019` `[AGENT]`** mengonversi menjadi entri `pakar-lapangan/`.

---

## Synchronization Gate 1 (`SG-01`): Pengesahan Baseline As-Is

- [ ] **`PH-0020` `[HYBRID]`** **Review Arsitek Sistem (`SG-01`):** Verifikasi ulang model CALM As-Is terhadap temuan `PH-0013C`–`PH-0019`, catat deviasi aktual (mis. ketimpangan skema Bank Oneda vs DSSD SIPD & celah data fiskal), dan sahkan kesiapan merancang arsitektur **To-Be (`PH-0021`)**.
