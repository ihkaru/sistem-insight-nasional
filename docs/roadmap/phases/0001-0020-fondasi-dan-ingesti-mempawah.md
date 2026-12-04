# Fase `PH-0001` – `PH-0020`: Kondisi As-Is Penuh, Audit Data Terbuka, & Ingesti Lapangan Mempawah

**Rentang Waktu Estimasi:** Bulan 1–3 (`2026 Q4 – 2027 Q1`)  
**Status Saat Ini:** Fondasi awal, CALM As-Is + 61 diagram SVG, 24+ regulasi resmi, 26 Target RPJMD KEM-PPKF, audit 23 CKAN Mempawah & Kalbar, audit publik `5.338` indikator DSSD SIPD e-Walidata (`6102`), kamus JSON SDSN, pendaftaran `BPS_WEBAPI_KEY` di Infisical, serta **kerangka spasial Wilkerstat `2026_1` (`1.333` SLS, `67/67` desa lengkap) + skema mikro SE2026/DTSEN (`PH-0015`)** **SELESAI**. Tersisa fase jalankan-cepat (`PH-0013C`–`PH-0014`) serta jalur pengumpulan manual/kerja sama (`PH-0008`, `PH-0010`, `PH-0016`–`PH-0019`).

---

## Wave 0: Inisiasi & Arsitektur As-Is (`[AGENT]` — Selesai)

- [x] **`PH-0001` `[AGENT]`** Inisialisasi repositori, `@finos/calm-cli`, dan skill AI (`claude` & `codex`).
- [x] **`PH-0002` `[AGENT]`** Riset awal kerangka hukum SSN/SDI/SPBE/UU PDP serta Perbup Mempawah 70 & 71/2020.
- [x] **`PH-0003` `[AGENT]`** Probe teknis API `satudata.mempawahkab.go.id`, `data.kalbarprov.go.id`, `jdih.mempawahkab.go.id`, dan portal BPS.
- [x] **`PH-0004` `[AGENT]`** Bangun struktur folder 6 tingkatan (`docs/references/`) dan `actor-registry.json` berbasis `entity_id` kanonis.
- [x] **`PH-0005` `[AGENT]`** Tetapkan 8 Prinsip EA, 12 Risiko, model **FINOS CALM As-Is** (14 pemeran, `16` sistem/aset termasuk SE2026 FASIH/IPAS & Wilkerstat `2026_1`, `3` flow, `3` kontrol) lulus `calm validate --strict`, plus 4 diagram Mermaid kurasi & 61 SVG `calm docify --export-diagrams svg`.

---

## Wave 1: Ingesti Dual-Track (`[AGENT - Cepat]` vs `[HUMAN - Panjang]`)

- [x] **`PH-0006` `[AGENT]`** Unduh & ekstrak 24+ PDF regulasi resmi nasional, provinsi Kalbar, dan Kab. Mempawah (`UU 16/1997`, `PP 51/1999`, `Perpres 39/2019`, `UU 27/2022 PDP`, `Inpres 4/2025 DTSEN`, `Permendagri 70/2019 & 5/2024`, `Kepmendagri 050-5889`, `Perban BPS 4/2019, 4/2020, 5/2020, 3/2022, 10/2023`, `Kepka 846/2024 & 996/2025 Batang Tubuh`, `RUU Statistik Draft I Baleg 2025`, `Pergub Kalbar 119/2019`, `SK Bupati 391/2019`, `Perbup 53/2020`, `Perda 3/2024 RPJPD`, `Perda 3/2025 RPJMD`, `Draft Rencana Aksi SDI 2024–2026`).
- [x] **`PH-0007` `[AGENT]`** Ekstrak PDF pelatihan ROMANTIK v3 (7 PDF), paparan SDSN Prof. Setia Pramana, kamus JSON SDSN (`1.182` SDS, `648` konsep, `164` klasifikasi), materi interviu & LK EPSS/TPSS 2026, serta prosedur pemeriksaan estimasi & `RSE`.
- [ ] **`PH-0008` `[HUMAN - Panjang]`** Lengkapi sisa PDF yang tidak dapat ditarik CLI: PDF resmi Juknis PSS/TPSS dari SPA `https://jdih.bps.go.id/`, berkas **SK TPI EPSS `500.14.1/133/DISKOMINFO/2026`**, **RKPD tahunan**, dan **Daftar Data Prioritas** dari `https://jdih.mempawahkab.go.id/` (WAF `aaPanel`), serta dokumentasi internal **INDAH / SDMX BPS** dari `https://indah.bps.go.id/`.
- [x] **`PH-0009` `[AGENT]`** Kurasi materi inti ke [`01-nasional/materi-pelatihan/`](../../references/01-nasional/materi-pelatihan/README.md) (`2026-bps-ri-pss-kurasi-11-modul.md` & `2026-bps-romantik-v3-kurasi.md`; akan diperkaya kembali begitu dokumen teknis INDAH/SDMX dari `PH-0008` tersedia).
- [ ] **`PH-0010` `[HUMAN - Panjang]`** Kumpulkan tautan video YouTube bimtek resmi BPS RI/SDI/SDMX/EPSS pilihan ke [`01-nasional/transkrip-video/`](../../references/01-nasional/transkrip-video/README.md).
- [ ] **`PH-0011` `[AGENT]`** Tarik transkrip/subtitle video dari `PH-0010`, ringkas poin operasional & kutipan pakar.
- [x] **`PH-0012` `[HUMAN]`** Daftarkan & simpan **`BPS_WEBAPI_KEY`** ke Infisical environment `dev` (`https://secrets.dvlpid.my.id/api`) serta verifikasi injeksi `infisical run` terhadap domain `6104` & `6100` *(selesai `2026-12-04`: akses aktif ke 434 var Mempawah & 314 var Kalbar)*.
- [x] **`PH-0013` `[AGENT]`** Audit penuh CKAN `satudata.mempawahkab.go.id` (**426 dataset**, **3.915 resource**, **23 organisasi**) dan `data.kalbarprov.go.id` (**15.204 dataset**, **332 kecocokan Mempawah**).
- [x] **`PH-0013B` `[AGENT]`** Arsipkan & petakan **26 Target Indikator Tujuan & Sasaran RPJMD Mempawah 2025–2029 (Tabel 3.3 KEM-PPKF)** langsung ke 23 organisasi CKAN dan kode SDSN ([`rpjmd-2025-2029-target-indikator-kem-ppkf.md`](../../references/03-kabupaten-kota/61.02-mempawah/regulasi/rpjmd-2025-2029-target-indikator-kem-ppkf.md)).
- [ ] **`PH-0013C` `[AGENT - Cepat]`** ***Schema Profiling* 3.915 Berkas Aktual Bank Oneda:** Unduh sampel representatif berkas XLSX/CSV (prioritas 5 OPD: `Dinkes-PPKB`, `Distan KPKP`, `RSUD dr. Rubini`, `DPMPTSPKUKM`, `BPKAD`) untuk memetakan variasi header bertingkat, sel tergabung (*merged cells*), pemisah ribuan, dan kolom wilayah.
- [ ] **`PH-0013D` `[AGENT - Cepat]`** **Ingesti Konteks Fiskal Daerah (`DJPK Kemenkeu / APBD`):** Tarik data realisasi APBD, PAD, dan TKDD/Dana Desa Kabupaten Mempawah (`djpk.kemenkeu.go.id`) sebagai pasangan analitik bagi `BPKAD` (*Lokus Emas 2028*).
- [ ] **`PH-0013E` `[AGENT - Cepat]`** **Kurasi Awal 23 OPD & 4 Desa Cantik dari Arsip Lokal:** Ekspor pemetaan awal variabel unggulan 23 OPD (`Kamus SDS Hari 2`) ke profil awal `opd-dinas/` serta kurasi profil/SOP 4 *Desa Cantik* (`Sejegi`, `Pasir Palembang`, `Pasir Wan Salim`, `Sungai Bakau Kecil`) ke `04-desa-kelurahan/61.02-mempawah/`.
- [ ] **`PH-0014` `[AGENT - Cepat]`** *(Unblocked oleh `PH-0012`)* Tarik & indeks katalog penuh **434 variabel + 13 tabel statis domain `6104` (Mempawah)** serta **314 variabel domain `6100` (Kalbar)** dari `webapi.bps.go.id` via `infisical run`.
- [x] **`PH-0015` `[AGENT - Cepat]`** Lengkapi **3 kode BPS desa hilang (`Bum-bun` `6104121003`, `Pentek` `6104121001`, `Semudun` `6104110001` -> `67/67 matched`)** di [`master-kode-wilayah-10digit.md`](../../references/04-desa-kelurahan/61.02-mempawah/master-kode-wilayah-10digit.md) dan integrasikan poligon GeoJSON resmi **9 Kecamatan, 67 Desa, & 1.333 SLS/Sub-SLS + `6104_muatan.csv` + rekap landmark teranonimisasi** ke [`wilkerstat-2026/`](../../references/04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/catatan-anomali-wilkerstat-6104.md) *(selesai `2026-12-04` dari arsip Wilkerstat ter-approve provinsi; ditambah skema non-PII `SE2026`/`DTSEN` di [`skema-mikro-se2026-dan-dtsen.md`](../../references/05-standar-teknis-interoperabilitas/skema-mikro-se2026-dan-dtsen.md))*.
- [ ] **`PH-0016` `[HUMAN - Panjang]`** *(Progres parsial `2026-12-04`: **`5.338` indikator DSSD Kab. Mempawah + `7.532` tautan `subkegiatan` APBD (`2017–2026`) berhasil diekstrak & diaudit dari portal publik `public_dssd_tabel`** ke [`audit-dssd-sipd-ewalidata-6102.md`](../../references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/audit-dssd-sipd-ewalidata-6102.md))* — Tersisa pertemuan koordinasi resmi dengan **Diskominfo (Walidata)** dan **Bapperida (Koordinator Forum SDI)** Mempawah untuk: (1) memperoleh lampiran kesepakatan data e-Walidata (`https://drive.google.com/drive/folders/1yN8e22Uk8whD8cbUHbCiEJc1DBjklVl`), (2) menyinkronkan data privat/draft SIPD-RI yang belum terpublikasi, dan (3) menyepakati daftar data prioritas analitik daerah.
- [ ] **`PH-0017` `[HYBRID]`** Lengkapi profil operasional 23 OPD secara bertahap (prioritas Gelombang Awal: **2 Lokus Emas 2028 `BPKAD` & `DPMPTSPKUKM`**, ditambah `Dinkes-PPKB`, `Disperindagnaker`, `Distan KPKP`, `DINSOSPPPAPMPEMDES`) serta pendampingan **4 OPD yang belum mengisi LK-01** (`dinsospppapmpemdes`, `dinas-perpustakaan-dan-kearsipan`, `badan-perencanaan-pembangunan-daerah`, `sekretariat-daerah`).
- [ ] **`PH-0018` `[HUMAN - Panjang]`** Wawancarai pakar statistik BPS Mempawah dan penanggung jawab data/operator OPD prioritas mengenai definisi lapangan, *break-in-series*, keterlambatan input, dan pertanyaan kebijakan Bupati/Kepala Dinas.
- [ ] **`PH-0019` `[AGENT]`** Dokumentasikan hasil wawancara `PH-0018` ke `docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/` sesuai `expert-context.schema.json`.

---

## Synchronization Gate 1 (`SG-01`): Pengesahan Baseline As-Is

- [ ] **`PH-0020` `[HYBRID]`** **Review Arsitek Sistem (`SG-01`):** Verifikasi ulang model CALM As-Is terhadap temuan `PH-0013C`–`PH-0019`, catat deviasi aktual (mis. ketimpangan skema Bank Oneda vs DSSD SIPD & celah data fiskal), dan sahkan kesiapan merancang arsitektur **To-Be (`PH-0021`)**.
