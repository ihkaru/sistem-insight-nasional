# Fase `PH-0001` – `PH-0020`: Fondasi Konteks, CALM As-Is, & Ingesti Studi Kasus Mempawah

Status Ringkas: `PH-0001` s.d. `PH-0007` dan `PH-0013` **SELESAI** (`2026-12-04`); `PH-0009` **SEBAGIAN** (11 modul PSS 2026 terkurasi); fase lainnya **SIAP JALAN**.

---

## Wave 0: Inisiasi Repositori & Pemetaan As-Is

- [x] **`PH-0001` `[AGENT]`** Inisialisasi repositori `sistem-insight-nasional`, instalasi `@finos/calm-cli`, dan aktivasi skill AI (`calm init-ai -p claude` & `-p codex`).
- [x] **`PH-0002` `[AGENT]`** Riset awal & verifikasi regulasi SSN/SDI nasional (`UU 16/1997`, `PP 51/1999`, `Perpres 39/2019`, `Permen PPN 16-18/2020`, `Permendagri 5/2024`, `Perban BPS 4/2019, 5/2020, 3/2022, 10/2023`, `RUU Statistik`) serta `Perbup Mempawah 70 & 71/2020`.
- [x] **`PH-0003` `[AGENT]`** Probe teknis langsung API `satudata.mempawahkab.go.id` (426 dataset, 23 OPD), `data.kalbarprov.go.id`, `jdih.mempawahkab.go.id`, dan portal BPS (`webapi`, `indah`, `romantik`, `sirusa`).
- [x] **`PH-0004` `[AGENT]`** Rancang struktur `docs/references/` multi-level anti-rapuh dan `actor-registry.json` dengan `entity_id` kanonis.
- [x] **`PH-0005` `[AGENT]`** Susun **Prinsip Arsitektur Enterprise (`EA-01`–`EA-08`)**, **Register Risiko (`RISK-01`–`RISK-12`)**, serta model arsitektur **As-Is Lengkap** dengan FINOS CALM (`v0.2.0-as-is-complete`: 14 pemeran & 14 sistem termasuk SIPD e-Walidata, SPESIAL, DTSEN, JIGN BIG, SIKD Kemenkeu, Prodeskel/SDGs Desa), lulus `calm validate --strict`, dan kompilasi dokumentasi (`calm docify`). *(Syarat mutlak sebelum perancangan model To-Be pada `PH-0021`)*.

---

## Wave 1: Ingesti Sumber Konteks Multimodal & Audit Penuh Mempawah

- [x] **`PH-0006` `[HUMAN -> AGENT]`** Pengunduhan 14 PDF regulasi resmi dari JDIH BPK RI & `peraturan.go.id` (termasuk **Perbup Mempawah No. 70 & 71/2020**, UU 16/1997, PP 51/1999, UU 6/2014, Perpres 39/2019, Permen PPN 16–18/2020, Permendagri 5/2024, Perban BPS 4/2019, 4/2020, 3/2022, 10/2023) ke `raw/`. *(Sisa dokumen manual tercatat di `00-index/context-source-catalog.md`).*
- [x] **`PH-0007` `[AGENT]`** Ekstrak seluruh 14 PDF dari `PH-0006` ke `extracted/*.txt` dan perbarui `regulasi-daerah-mempawah.md` (Pasal 1–12 Perbup 70/2020 & Pasal 1–19 Perbup 71/2020, termasuk peran Kecamatan sebagai Walidata Pendukung & bebas MoU/biaya Pasal 17).
- [ ] **`PH-0008` `[HUMAN]`** Lengkapi materi PDF PPT pelatihan yang masih belum tersedia lokal (slide EPSS 2026 pusat, INDAH MS-Keg/Var/Ind, SDMX, Perban BPS 5/2020, Kepka BPS 996/2025 & 846/2024). *(7 PDF Pelatihan ROMANTIK v3 2026 sudah tersedia & terunduh).*
- [ ] **`PH-0009` `[AGENT]`** Ekstrak & kurasi materi pelatihan ke `docs/references/01-nasional/materi-pelatihan/` *(Progres: **11 modul PSS 2026** + **7 PDF lengkap ROMANTIK v3 2026** sudah diekstrak & dikurasi di `2026-bps-ri-pss-kurasi-11-modul.md` dan `2026-bps-romantik-v3-kurasi.md`; menunggu tambahan modul EPSS/SDMX/INDAH dari `PH-0008`)*.
- [ ] **`PH-0010` `[HUMAN]`** Kurasi daftar URL video YouTube resmi (bimtek BPS RI, Satu Data Indonesia, sosialisasi EPSS/SDMX/Desa Cantik) yang relevan sebagai konteks tambahan.
- [ ] **`PH-0011` `[AGENT]`** Tarik transkrip/subtitle video dari `PH-0010`, ringkas poin operasional & kutipan pakar, dan simpan di `docs/references/01-nasional/transkrip-video/`.
- [ ] **`PH-0012` `[HUMAN]`** Daftarkan akun resmi dan ambil `BPS_WEBAPI_KEY` melalui `https://webapi.bps.go.id/developer/` (simpan di secret manager / `.env` lokal, **jangan commit ke git**).
- [x] **`PH-0013` `[AGENT]`** Audit katalog penuh seluruh **426 dataset** & **3.915 resource** di `satudata.mempawahkab.go.id` lintas 23 OPD (`audit-ckan-mempawah-2026-12-04.json` & `daftar-opd-terdaftar.md`).
- [ ] **`PH-0014` `[AGENT]`** Petakan inventaris variabel & indikator yang tersedia di `webapi.bps.go.id` untuk domain `6104` (Kab. Mempawah) dan `6100` (Kalbar) sebagai katalog rujukan statistik dasar.
- [ ] **`PH-0015` `[AGENT]`** Verifikasi daftar 67 desa/kelurahan Mempawah beserta kode wilayah 10-digit Kemendagri dan BPS ke dalam tabel referensi kanonis di `docs/references/04-desa-kelurahan/61.02-mempawah/`.
- [ ] **`PH-0016` `[HUMAN]`** Lakukan pertemuan koordinasi awal dengan Walidata (Diskominfo Mempawah) & Koordinator (Bapperida) untuk menyelaraskan prioritas data daerah (RPJMD/RKPD) dan akses kolaboratif Bank Oneda.
- [ ] **`PH-0017` `[HYBRID]`** Pilih 3–5 OPD percontohan awal (mis. Dinkes PPKB, Dinas Pertanian KP & Perikanan, Dinsos PPPAPMPEMDES, Disperindagaker) dan lengkapi profil OPD menggunakan `_template-opd.md`.
- [ ] **`PH-0018` `[HUMAN]`** Wawancarai pakar statistik BPS Mempawah dan penyelenggara lapangan pada 3–5 OPD percontohan untuk menangkap kendala pencatatan, *break in series*, dan pertanyaan kebijakan prioritas.
- [ ] **`PH-0019` `[AGENT]`** Dokumentasikan hasil wawancara `PH-0018` ke `docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/` dengan tautan ke dataset terkait.
- [ ] **`PH-0020` `[HYBRID]`** Tinjau ulang model CALM As-Is berdasarkan temuan penuh `PH-0006`–`PH-0019`, catat gap utama As-Is, dan sahkan baseline sebelum masuk ke desain arsitektur **To-Be** (`PH-0021`).
